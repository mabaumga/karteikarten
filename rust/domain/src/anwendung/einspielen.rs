//! JSON-Upload (Paket 5f, KK-18, KK-40): eine geprüfte Datei ([`Lerninhalt`]) gegen den Bestand
//! abgleichen, als Vorschau zeigen und erst nach Bestätigung einspielen. Die Zuordnung folgt dem
//! `JSONImporter` der Django-Fassung: Buch per Name und Band, Schulfach per Name, Jahrgangsstufe
//! per Stufe, Kapitel per Name im Buch, Block per Name im Kapitel, Karte per **Begriff** im Block
//! (`get_or_create(lernblock=…, begriff=…)`).
//!
//! Bewusst anders als Django (Marc, 24.12.2026, KK-40): Ein vorhandener Block verliert seine Karten
//! nicht. Gleiche Karten bleiben unberührt, geänderte werden geändert, beide behalten Lernstand und
//! Antworten; Karten, die in der Datei fehlen, bleiben, außer die Bestätigung sagt „entfernen“.

use crate::id::LehrwerkId;
use crate::lerninhalt::{Json, Karteninhalt, Lerninhalt};
use crate::ports::{
    Bestaende, Bestandsbuch, Bestandskarte, Bezug, Einspielplan, Ergebnis, Fehlkarte, Offlinekarte,
    Planblock, Planbuch, Plankapitel, Protokoll, Umwelt,
};

/// Woher die Datei kommt: der bereinigte Dateiname und die Prüfsumme (SHA-256, hexadezimal).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Herkunft {
    pub dateiname: String,
    pub hash: String,
}

/// Der Plan mit dem, was die Vorschau zusätzlich zeigt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vorschau {
    pub plan: Einspielplan,
    /// Begriffe, die in einem Block der Datei mehrfach vorkommen (der letzte Eintrag gilt).
    pub doppelte_begriffe: Vec<String>,
}

/// Die Zähler der Vorschau und des Ergebnisses.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Zaehler {
    pub buch_neu: bool,
    pub kapitel_neu: usize,
    pub kapitel_vorhanden: usize,
    pub bloecke_neu: usize,
    pub bloecke_vorhanden: usize,
    pub karten_neu: usize,
    pub karten_geaendert: usize,
    pub karten_unveraendert: usize,
    pub karten_fehlend: usize,
    /// Lernstände und Antworten an den fehlenden Karten (gehen beim Entfernen verloren).
    pub lernstaende_fehlend: usize,
    pub antworten_fehlend: usize,
}

/// Zählt einen Plan aus.
pub fn zaehlen(plan: &Einspielplan) -> Zaehler {
    let mut z = Zaehler {
        buch_neu: plan.buch.id.is_none(),
        ..Zaehler::default()
    };
    for k in &plan.kapitel {
        if k.id.is_some() {
            z.kapitel_vorhanden += 1;
        } else {
            z.kapitel_neu += 1;
        }
        for b in &k.bloecke {
            if b.id.is_some() {
                z.bloecke_vorhanden += 1;
            } else {
                z.bloecke_neu += 1;
            }
            z.karten_neu += b.neu.len();
            z.karten_geaendert += b.aendern.len();
            z.karten_unveraendert += b.unveraendert.len();
            z.karten_fehlend += b.fehlend.len();
            z.lernstaende_fehlend += b.fehlend.iter().map(|f| f.lernstaende).sum::<usize>();
            z.antworten_fehlend += b.fehlend.iter().map(|f| f.antworten).sum::<usize>();
        }
    }
    z
}

/// Ergebnis der Bestätigung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Einspielausgang {
    Eingespielt {
        plan: Einspielplan,
        buch: LehrwerkId,
    },
    /// Der Bestand hat sich seit der Vorschau geändert; nichts geschrieben, hier die neue Vorschau.
    Veraltet(Vorschau),
}

/// Eine gespeicherte Karte in der Form, die der Upload schreibt (zum Vergleich).
fn gespeichert(f: &Offlinekarte) -> Karteninhalt {
    Karteninhalt {
        begriff: f.begriff.clone(),
        definition: f.definition.clone(),
        beispiele: f.beispiele.clone(),
        beispiel_json: Json::aus_text(&f.beispiel_json),
        zusatz_label: f.zusatz_label.clone(),
        zusatz_wert: f.zusatz_wert.clone(),
        zusatz_json: Json::aus_text(&f.zusatz_json),
        tags: Json::aus_text(&f.tags),
        seite: f.seite.clone(),
    }
}

/// Die Karten der Datei je Begriff: der letzte Eintrag gilt, an der Stelle des ersten (Djangos
/// `get_or_create` mit Aktualisieren).
fn je_begriff(karten: &[Karteninhalt], doppelt: &mut Vec<String>) -> Vec<Karteninhalt> {
    let mut liste: Vec<Karteninhalt> = Vec::new();
    for k in karten {
        match liste.iter_mut().find(|v| v.begriff == k.begriff) {
            Some(vorher) => {
                if !doppelt.contains(&k.begriff) {
                    doppelt.push(k.begriff.clone());
                }
                *vorher = k.clone();
            }
            None => liste.push(k.clone()),
        }
    }
    liste
}

fn karten_abgleichen(
    block: &mut Planblock,
    datei: Vec<Karteninhalt>,
    bestand: Option<&[Bestandskarte]>,
) {
    let bestand = bestand.unwrap_or_default();
    block.fehlend = bestand
        .iter()
        .filter(|b| !datei.iter().any(|k| k.begriff == b.felder.begriff))
        .map(|b| Fehlkarte {
            id: b.felder.id,
            begriff: b.felder.begriff.clone(),
            lernstaende: b.lernstaende,
            antworten: b.antworten,
        })
        .collect();
    for k in datei {
        match bestand.iter().find(|b| b.felder.begriff == k.begriff) {
            None => block.neu.push(k),
            Some(b) if gespeichert(&b.felder) == k => block.unveraendert.push(b.felder.id),
            Some(b) => block.aendern.push((b.felder.id, k)),
        }
    }
}

fn nachricht(plan: &Einspielplan) -> String {
    let z = zaehlen(plan);
    let entfernt = if plan.entfernen { z.karten_fehlend } else { 0 };
    format!(
        "Erfolgreich eingespielt: {} Blöcke, {} Karten ({} neu, {} geändert, {} entfernt)",
        plan.protokoll.anzahl_bloecke,
        plan.protokoll.anzahl_karten,
        z.karten_neu,
        z.karten_geaendert,
        entfernt
    )
}

/// Die Vorschau: was das Einspielen der Datei ändern würde. Schreibt nichts.
pub async fn vorschau<B: Bestaende>(
    b: &B,
    inhalt: &Lerninhalt,
    herkunft: &Herkunft,
) -> Ergebnis<Vorschau> {
    let meta = &inhalt.buch;
    let schulfach = match b
        .schulfaecher()
        .await?
        .into_iter()
        .find(|f| f.name == meta.fach)
    {
        Some(f) => Bezug::Vorhanden(f.id),
        None => Bezug::Neu(meta.fach.clone()),
    };
    let bestand: Option<Bestandsbuch> = b.einspielbestand(&meta.lehrwerk, &meta.band).await?;
    let jahrgangsstufe = match meta.klasse {
        Some(k) => Some(
            match b
                .jahrgangsstufen()
                .await?
                .into_iter()
                .find(|s| s.stufe == k)
            {
                Some(s) => Bezug::Vorhanden(s.id),
                None => Bezug::Neu(k),
            },
        ),
        None => bestand
            .as_ref()
            .and_then(|x| x.jahrgangsstufe)
            .map(Bezug::Vorhanden),
    };
    // Vorhandenes Buch: Verlag und Sprachen nur, wenn die Datei welche nennt.
    let verlag = match (&bestand, meta.verlag.is_empty()) {
        (Some(x), true) => x.verlag.clone(),
        _ => meta.verlag.clone(),
    };
    let sprachen = match (&bestand, meta.sprachen.wahr()) {
        (Some(x), false) => x.sprachen.clone(),
        _ => meta.sprachen.als_text(),
    };
    let buch = Planbuch {
        id: bestand.as_ref().map(|x| x.id),
        name: meta.lehrwerk.clone(),
        band: meta.band.clone(),
        verlag,
        sprachen,
        schulfach,
        jahrgangsstufe,
    };

    let feld_konfiguration = inhalt.felder.als_text();
    let mut doppelt = Vec::new();
    let mut kapitel = Vec::new();
    let mut anzahl_karten = 0;
    let mut anzahl_bloecke = 0;
    for (reihenfolge, k) in inhalt.kapitel.iter().enumerate() {
        let vorhanden = bestand
            .as_ref()
            .and_then(|x| x.kapitel.iter().find(|e| e.name == k.name));
        let mut bloecke = Vec::new();
        for bl in &k.bloecke {
            let alt = vorhanden.and_then(|e| e.bloecke.iter().find(|x| x.name == bl.name));
            let mut plan = Planblock {
                id: alt.map(|x| x.id),
                name: bl.name.clone(),
                beschreibung: bl.beschreibung.clone(),
                bidirektional: bl.bidirektional,
                feld_konfiguration: feld_konfiguration.clone(),
                neu: Vec::new(),
                aendern: Vec::new(),
                unveraendert: Vec::new(),
                fehlend: Vec::new(),
            };
            let karten = je_begriff(&bl.karten, &mut doppelt);
            anzahl_karten += karten.len();
            anzahl_bloecke += 1;
            karten_abgleichen(&mut plan, karten, alt.map(|x| x.karten.as_slice()));
            bloecke.push(plan);
        }
        kapitel.push(Plankapitel {
            id: vorhanden.map(|e| e.id),
            name: k.name.clone(),
            beschreibung: k.beschreibung.clone(),
            reihenfolge: i64::try_from(reihenfolge).unwrap_or(i64::MAX),
            bloecke,
        });
    }
    let mut plan = Einspielplan {
        buch,
        kapitel,
        entfernen: false,
        protokoll: Protokoll {
            dateiname: herkunft.dateiname.clone(),
            datei_hash: herkunft.hash.clone(),
            nachricht: String::new(),
            anzahl_karten,
            anzahl_bloecke,
        },
    };
    plan.protokoll.nachricht = nachricht(&plan);
    Ok(Vorschau {
        plan,
        doppelte_begriffe: doppelt,
    })
}

/// Die bestätigte Vorschau einspielen. Der Plan wird neu gerechnet; weicht er von der gezeigten
/// Vorschau ab (jemand hat inzwischen etwas geändert), wird nichts geschrieben. Karten, die in der
/// Datei fehlen, werden nur mit `entfernen` entfernt.
pub async fn einspielen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    inhalt: &Lerninhalt,
    herkunft: &Herkunft,
    gezeigt: &Einspielplan,
    entfernen: bool,
) -> Ergebnis<Einspielausgang> {
    let neu = vorschau(b, inhalt, herkunft).await?;
    if &neu.plan != gezeigt {
        return Ok(Einspielausgang::Veraltet(neu));
    }
    let mut plan = neu.plan;
    plan.entfernen = entfernen;
    plan.protokoll.nachricht = nachricht(&plan);
    let buch = b.einspielen(&plan, u.jetzt()).await?;
    Ok(Einspielausgang::Eingespielt { plan, buch })
}
