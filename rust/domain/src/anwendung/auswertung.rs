//! Auswertung: Fortschritt einer Kartenmenge, eines Blocks, gegliedert nach Schulfach und
//! Lehrwerk, und die Kennzahlen der Startseite. Gezählt wird nur, was das Konto gewählt hat.

use std::collections::HashSet;

use chrono::{Days, NaiveDate};

use crate::id::{BenutzerId, KarteId, LehrwerkId, LernblockId, SchulfachId};
use crate::lernmodus::Lernmodus;
use crate::lernstoff::{EingeordneterBlock, Karte, Schulfach};
use crate::ports::{Benutzerstatistik, Bestaende, Ergebnis, Umwelt};
use crate::statistik::{
    self, Auswertung, Blockzustand, Marke, Summe, VERLAUF_TAGE, erste_antwort_je_karte, quote,
};

/// Auswertung einer beliebigen Kartenmenge (`kartenmenge_fortschritt`); der Tagesverlauf nur,
/// wenn ein Block genannt ist. Legt keine Stände an.
pub async fn kartenmenge_auswerten<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    karten: &[Karte],
    verlauf_fuer: Option<LernblockId>,
) -> Ergebnis<Auswertung> {
    let ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
    let ergebnisse = b.lernergebnisse(benutzer, &ids).await?;
    let erste = erste_antwort_je_karte(&ergebnisse);
    let richtig = erste.values().filter(|r| **r).count();
    let heute = u.heute();
    let staende = b.kartenstaende(benutzer, &ids).await?;
    let beantwortet: HashSet<KarteId> = erste.keys().copied().collect();
    let verlauf = match verlauf_fuer {
        Some(block) => {
            let ab = heute
                .checked_sub_days(Days::new(VERLAUF_TAGE - 1))
                .unwrap_or(heute);
            let tage = b.tagesstatistiken(benutzer, block, ab).await?;
            statistik::verlauf(&tage, heute)
        }
        None => Vec::new(),
    };
    Ok(Auswertung {
        anzahl_karten: karten.len(),
        erstversuch_richtig: richtig,
        erstversuch_gesamt: erste.len(),
        erstversuch_quote: quote(richtig, erste.len()),
        problemkarten: statistik::problemkarten(karten, &ergebnisse),
        verlauf,
        zuletzt_gelernt: ergebnisse.iter().map(|e| e.zeitstempel).max(),
        zustand: statistik::kartenzustand(karten, &staende, &beantwortet, heute),
    })
}

/// Auswertung eines Blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockauswertung {
    pub block: EingeordneterBlock,
    pub auswertung: Auswertung,
}

/// Fortschritt eines Blocks (`block_fortschritt`); jeder Angemeldete darf ihn ansehen.
pub async fn block_auswerten<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    block: LernblockId,
) -> Ergebnis<Option<Blockauswertung>> {
    let Some(e) = b.lernblock(block).await? else {
        return Ok(None);
    };
    Ok(Some(auswerten(b, u, benutzer, e).await?))
}

async fn auswerten<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    block: EingeordneterBlock,
) -> Ergebnis<Blockauswertung> {
    let karten = b.karten_des_blocks(block.block.id).await?;
    let auswertung = kartenmenge_auswerten(b, u, benutzer, &karten, Some(block.block.id)).await?;
    Ok(Blockauswertung { block, auswertung })
}

/// Ein Lehrwerk in der Gliederung; `lehrwerk` fehlt für „Ohne Lehrwerk“.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lehrwerksgruppe {
    pub lehrwerk: Option<LehrwerkId>,
    pub name: String,
    pub bloecke: Vec<Blockauswertung>,
    pub summe: Summe,
}

/// Ein Schulfach in der Gliederung; `schulfach` fehlt für „Ohne Schulfach“.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schulfachgruppe {
    pub schulfach: Option<SchulfachId>,
    pub name: String,
    pub lehrwerke: Vec<Lehrwerksgruppe>,
    pub summe: Summe,
}

/// Die Fortschrittsseite (`fortschritt`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fortschrittsseite {
    pub bloecke: Vec<Blockauswertung>,
    pub schulfaecher: Vec<Schulfachgruppe>,
    pub summe: Summe,
    pub statistik: Benutzerstatistik,
}

/// Gruppen nach Merkmal (Schlüssel und Sortiertext); `None` ist die Gruppe ohne Merkmal.
type Gruppen<K> = Vec<(Option<(K, String)>, Vec<Blockauswertung>)>;

/// Bündeln nach einem Merkmal, Reihenfolge des ersten Auftretens, dann sortiert: ohne Merkmal
/// zuletzt, sonst nach dem Sortiertext.
fn gruppieren<K: PartialEq + Clone>(
    eintraege: Vec<Blockauswertung>,
    merkmal: impl Fn(&Blockauswertung) -> Option<(K, String)>,
) -> Gruppen<K> {
    let mut gruppen: Gruppen<K> = Vec::new();
    for e in eintraege {
        let m = merkmal(&e);
        let schluessel = m.as_ref().map(|(k, _)| k.clone());
        match gruppen
            .iter_mut()
            .find(|(g, _)| g.as_ref().map(|(k, _)| k.clone()) == schluessel)
        {
            Some((_, liste)) => liste.push(e),
            None => gruppen.push((m, vec![e])),
        }
    }
    gruppen.sort_by(|(a, _), (c, _)| {
        let sa = (
            a.is_none(),
            a.as_ref().map(|(_, n)| n.clone()).unwrap_or_default(),
        );
        let sc = (
            c.is_none(),
            c.as_ref().map(|(_, n)| n.clone()).unwrap_or_default(),
        );
        sa.cmp(&sc)
    });
    gruppen
}

/// Fortschritt über die gewählten Blöcke, gegliedert nach Schulfach und Lehrwerk
/// (`gegliederter_fortschritt`).
pub async fn fortschrittsseite<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
) -> Ergebnis<Fortschrittsseite> {
    let mut bloecke = Vec::new();
    for e in gewaehlte(b, benutzer).await? {
        bloecke.push(auswerten(b, u, benutzer, e).await?);
    }
    let summe = statistik::summe(bloecke.iter().map(|e| &e.auswertung));
    let nach_fach = gruppieren(bloecke.clone(), |e| {
        e.block
            .einordnung
            .schulfach
            .as_ref()
            .map(|f| (f.id, f.name.clone()))
    });
    let schulfaecher = nach_fach
        .into_iter()
        .map(|(fach, eintraege)| {
            let summe = statistik::summe(eintraege.iter().map(|e| &e.auswertung));
            let lehrwerke = gruppieren(eintraege, |e| {
                e.block
                    .einordnung
                    .lehrwerk
                    .as_ref()
                    .map(|l| (l.id, l.anzeige()))
            })
            .into_iter()
            .map(|(lw, eintraege)| Lehrwerksgruppe {
                lehrwerk: lw.as_ref().map(|(id, _)| *id),
                name: lw.map_or_else(|| "Ohne Lehrwerk".to_string(), |(_, n)| n),
                summe: statistik::summe(eintraege.iter().map(|e| &e.auswertung)),
                bloecke: eintraege,
            })
            .collect();
            Schulfachgruppe {
                schulfach: fach.as_ref().map(|(id, _)| *id),
                name: fach.map_or_else(|| "Ohne Schulfach".to_string(), |(_, n)| n),
                lehrwerke,
                summe,
            }
        })
        .collect();
    Ok(Fortschrittsseite {
        bloecke,
        schulfaecher,
        summe,
        statistik: b.benutzerstatistik(benutzer).await?,
    })
}

/// Die gewählten Blöcke eines Kontos, in der Reihenfolge der Wahl (`_gewaehlte_bloecke`).
pub async fn gewaehlte<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
) -> Ergebnis<Vec<EingeordneterBlock>> {
    let mut liste = Vec::new();
    for id in b.gewaehlte_bloecke(benutzer).await? {
        if let Some(e) = b.lernblock(id).await? {
            liste.push(e);
        }
    }
    Ok(liste)
}

/// Eine Blockzeile der Startseite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockzeile {
    pub block: EingeordneterBlock,
    pub faellig: usize,
    pub anzahl: usize,
    pub zustand: Blockzustand,
    pub marke: Marke,
}

/// Die Startseite (`dashboard`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Startseite {
    pub bloecke: Vec<Blockzeile>,
    pub streak: i64,
    pub total_karten: usize,
    pub total_faellig: usize,
    pub heute_richtig: usize,
    pub heute_falsch: usize,
    /// Die angezeigten Schulfächer der gewählten Blöcke, nach Name, für den Filter.
    pub schulfaecher: Vec<Schulfach>,
    /// Der wirksame Filter; ein Wert, der keine Zahl ist, gilt als kein Filter.
    pub filter: Option<SchulfachId>,
    pub modus: Lernmodus,
}

/// Die Startseite mit den gewählten Blöcken, auf Wunsch nach angezeigtem Schulfach gefiltert.
/// Legt für jede Karte der gezeigten Blöcke den Stand an (wie Django). Die heutigen Antworten
/// zählen bei aktivem Filter nur in den gezeigten Blöcken; die Serie bleibt die des Kontos.
pub async fn startseite<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    filter: Option<SchulfachId>,
) -> Ergebnis<Startseite> {
    let alle = gewaehlte(b, benutzer).await?;
    let mut schulfaecher: Vec<Schulfach> = Vec::new();
    for e in &alle {
        if let Some(f) = &e.einordnung.schulfach
            && !schulfaecher.iter().any(|s| s.id == f.id)
        {
            schulfaecher.push(f.clone());
        }
    }
    schulfaecher.sort_by(|a, c| a.name.cmp(&c.name));
    let gezeigt: Vec<EingeordneterBlock> = match filter {
        Some(fach) => alle
            .into_iter()
            .filter(|e| {
                e.einordnung
                    .schulfach
                    .as_ref()
                    .is_some_and(|f| f.id == fach)
            })
            .collect(),
        None => alle,
    };
    let heute = u.heute();
    let statistik = b.benutzerstatistik(benutzer).await?;
    let mut zeilen = Vec::new();
    let (mut total_karten, mut total_faellig) = (0, 0);
    for e in gezeigt {
        let karten = b.karten_des_blocks(e.block.id).await?;
        let ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
        let mut faellig = 0;
        let mut naechste: Option<NaiveDate> = None;
        for stand in b.kartenstaende_sichern(benutzer, &ids, heute).await? {
            if stand.ist_faellig(heute) {
                faellig += 1;
            } else if naechste.is_none_or(|n| stand.naechste_wiederholung < n) {
                naechste = Some(stand.naechste_wiederholung);
            }
        }
        total_karten += karten.len();
        total_faellig += faellig;
        let marke = statistik::marke(
            &e.block.name,
            e.einordnung.schulfach.as_ref().map(|f| f.name.as_str()),
        );
        zeilen.push(Blockzeile {
            zustand: Blockzustand::berechnen(faellig, karten.len(), naechste, heute),
            faellig,
            anzahl: karten.len(),
            marke,
            block: e,
        });
    }
    let (von, bis) = u.tagesgrenzen(heute);
    let nur: Option<Vec<LernblockId>> =
        filter.map(|_| zeilen.iter().map(|z| z.block.block.id).collect());
    let heutige = b
        .lernergebnisse_zwischen(benutzer, von, bis, nur.as_deref())
        .await?;
    let heute_richtig = heutige.iter().filter(|e| e.richtig).count();
    Ok(Startseite {
        streak: statistik.streak,
        total_karten,
        total_faellig,
        heute_richtig,
        heute_falsch: heutige.len() - heute_richtig,
        schulfaecher,
        filter,
        modus: statistik.modus(),
        bloecke: zeilen,
    })
}
