//! Schritte für `features/domaene/einspielen.feature` (JSON-Upload, Paket 5f, KK-18, KK-40).
//! Die Dateien entstehen aus Tabellen mit festem Buch („Green Line“ Band 1, Englisch, Klasse 5,
//! „Unit 1“); gelesen werden sie wie ein Upload über `lerninhalt::lesen`.

use std::collections::HashMap;

use cucumber::gherkin::Step;
use cucumber::{given, then, when};
use karteikarten_domain::anwendung::einspielen::{Einspielausgang, Herkunft, Vorschau, zaehlen};
use karteikarten_domain::id::{KarteId, LernblockId};
use karteikarten_domain::lerninhalt::{self, Lerninhalt};
use karteikarten_domain::ports::{Einspielen, Lernstoff, Offline, Pflege, Sicherung, Umwelt};
use serde_json::{Value, json};

use super::{Welt, liste, tabelle};

/// Was die Schritte zum Upload sich merken.
#[derive(Debug, Default)]
pub struct Zustand {
    dateien: HashMap<String, Value>,
    vorschau: Option<(String, Vorschau)>,
    ausgang: Option<Einspielausgang>,
    fehler: Option<String>,
    nummern: HashMap<String, KarteId>,
}

fn herkunft(name: &str) -> Herkunft {
    Herkunft {
        dateiname: format!("{name}.json"),
        hash: format!("hash-{name}"),
    }
}

impl Welt {
    fn datei(&self, name: &str) -> Lerninhalt {
        let v = self
            .einspielen
            .dateien
            .get(name)
            .unwrap_or_else(|| panic!("keine Datei {name}"));
        lerninhalt::lesen(v.to_string().as_bytes()).unwrap()
    }

    async fn block_namens(&self, name: &str) -> Option<LernblockId> {
        self.speicher
            .lernbloecke()
            .await
            .unwrap()
            .into_iter()
            .find(|e| e.block.name == name)
            .map(|e| e.block.id)
    }

    /// Nach dem Einspielen: Blöcke und Karten unter ihrem Namen merken, damit die übrigen Schritte
    /// (Lernstand, Antworten) sie finden.
    async fn bestand_merken(&mut self) {
        for e in self.speicher.lernbloecke().await.unwrap() {
            self.bloecke.insert(e.block.name.clone(), e.block.id);
            for k in self.speicher.karten_des_blocks(e.block.id).await.unwrap() {
                self.karten.insert(k.begriff.clone(), k.id);
            }
        }
    }

    async fn vorschau_oeffnen(&mut self, name: &str) {
        let v = self
            .app()
            .einspiel_vorschau(&self.datei(name), &herkunft(name))
            .await
            .unwrap();
        self.einspielen.vorschau = Some((name.to_string(), v));
    }

    async fn einspielen_bestaetigt(&mut self, name: &str, entfernen: bool) {
        let gezeigt = match &self.einspielen.vorschau {
            Some((n, v)) if n == name => v.plan.clone(),
            _ => {
                self.vorschau_oeffnen(name).await;
                self.einspielen.vorschau.as_ref().unwrap().1.plan.clone()
            }
        };
        self.einspielen.nummern = self.karten.clone();
        let ausgang = self
            .app()
            .einspielen(&self.datei(name), &herkunft(name), &gezeigt, entfernen)
            .await
            .unwrap();
        self.einspielen.ausgang = Some(ausgang);
        self.bestand_merken().await;
    }
}

#[given(expr = "die Datei {string} enthält im Block {string} die Karten:")]
async fn datei_anlegen(w: &mut Welt, name: String, block: String, step: &Step) {
    let karten: Vec<Value> = tabelle(step)
        .into_iter()
        .map(|z| {
            let mut k = json!({"vorne": z["vorne"], "hinten": z["hinten"]});
            if let Some(b) = z.get("beispiel").filter(|b| !b.is_empty()) {
                k["beispiel"] = json!(b);
            }
            k
        })
        .collect();
    let datei = json!({
        "meta": {"fach": "Englisch", "lehrwerk": "Green Line", "band": 1, "klasse": 5},
        "felder": {"vorne": "Englisch", "hinten": "Deutsch"},
        "inhalt": [{"name": "Unit 1", "bloecke": [{"name": block, "karten": karten}]}],
    });
    w.einspielen.dateien.insert(name, datei);
}

#[given(expr = "die Datei {string} ist eingespielt")]
async fn eingespielt(w: &mut Welt, name: String) {
    w.einspielen_bestaetigt(&name, false).await;
    w.einspielen.vorschau = None;
}

#[given(expr = "ich die Vorschau der Datei {string} öffne")]
#[when(expr = "ich die Vorschau der Datei {string} öffne")]
async fn vorschau(w: &mut Welt, name: String) {
    w.vorschau_oeffnen(&name).await;
}

#[given(expr = "jemand die Karte {string} in der Verwaltung löscht")]
async fn karte_loeschen(w: &mut Welt, begriff: String) {
    w.speicher.karte_loeschen(w.karte(&begriff)).await.unwrap();
}

#[when(expr = "ich die Datei {string} einspiele")]
async fn einspielen(w: &mut Welt, name: String) {
    w.einspielen_bestaetigt(&name, false).await;
}

#[when(expr = "ich die Datei {string} einspiele und die fehlenden Karten entferne")]
async fn einspielen_entfernen(w: &mut Welt, name: String) {
    w.einspielen_bestaetigt(&name, true).await;
}

#[when("ich die gezeigte Vorschau bestätige und die fehlenden Karten entferne")]
async fn gezeigte_bestaetigen(w: &mut Welt) {
    let name = w.einspielen.vorschau.as_ref().unwrap().0.clone();
    w.einspielen_bestaetigt(&name, true).await;
}

#[when(
    expr = "ein Plan zur Datei {string} eingespielt wird, der zuletzt eine Karte ändert, die es nicht gibt"
)]
async fn plan_mit_fehler(w: &mut Welt, name: String) {
    let mut plan = w
        .app()
        .einspiel_vorschau(&w.datei(&name), &herkunft(&name))
        .await
        .unwrap()
        .plan;
    let block = plan.kapitel[0].bloecke.last_mut().unwrap();
    let inhalt = block
        .aendern
        .first()
        .map(|(_, k)| k.clone())
        .or_else(|| block.neu.first().cloned())
        .unwrap();
    block.aendern.push((KarteId::from_trusted(999_999), inhalt));
    let jetzt = w.umwelt.jetzt();
    w.einspielen.fehler = w.speicher.einspielen(&plan, jetzt).await.err().map(|f| f.0);
}

#[when("ich eine Datei hochlade, deren Karte keine Rückseite hat")]
async fn ungueltig(w: &mut Welt) {
    let datei = json!({
        "meta": {"fach": "Englisch", "lehrwerk": "Green Line"},
        "inhalt": [{"name": "Unit 1", "bloecke": [{"name": "B", "karten": [{"vorne": "geheim"}]}]}],
    });
    w.einspielen.fehler = lerninhalt::lesen(datei.to_string().as_bytes())
        .err()
        .map(|f| f.0);
}

// --- Dann ------------------------------------------------------------------------------------

fn gezeigte(w: &Welt) -> &Vorschau {
    &w.einspielen.vorschau.as_ref().expect("keine Vorschau").1
}

#[then(
    regex = r"^zeigt die Vorschau ein (neues|vorhandenes) Buch, (\d+) neues? Kapitel und (\d+) neuen Block$"
)]
async fn vorschau_struktur(w: &mut Welt, buch: String, kapitel: usize, bloecke: usize) {
    let z = zaehlen(&gezeigte(w).plan);
    assert_eq!(z.buch_neu, buch == "neues", "Buch neu");
    assert_eq!((z.kapitel_neu, z.bloecke_neu), (kapitel, bloecke));
}

#[then(
    expr = "zeigt die Vorschau {int} neue, {int} geänderte, {int} unveränderte und {int} fehlende Karten"
)]
async fn vorschau_karten(w: &mut Welt, neu: usize, geaendert: usize, gleich: usize, fehlt: usize) {
    let z = zaehlen(&gezeigte(w).plan);
    assert_eq!(
        (
            z.karten_neu,
            z.karten_geaendert,
            z.karten_unveraendert,
            z.karten_fehlend
        ),
        (neu, geaendert, gleich, fehlt)
    );
}

#[then(expr = "an den fehlenden Karten hängen {int} Lernstände und {int} Antworten")]
async fn vorschau_lernstand(w: &mut Welt, staende: usize, antworten: usize) {
    let z = zaehlen(&gezeigte(w).plan);
    assert_eq!(
        (z.lernstaende_fehlend, z.antworten_fehlend),
        (staende, antworten)
    );
}

#[then(expr = "nennt die Vorschau die doppelten Begriffe {string}")]
async fn doppelte(w: &mut Welt, begriffe: String) {
    assert_eq!(gezeigte(w).doppelte_begriffe, liste(&begriffe));
}

#[then(expr = "es gibt keinen Lernblock {string}")]
async fn kein_block(w: &mut Welt, name: String) {
    assert!(w.block_namens(&name).await.is_none());
}

#[then(expr = "enthält der Lernblock {string} die Karten {string}")]
async fn block_enthaelt(w: &mut Welt, name: String, begriffe: String) {
    let id = w.block_namens(&name).await.expect("Block fehlt");
    let karten: Vec<String> = w
        .speicher
        .karten_des_blocks(id)
        .await
        .unwrap()
        .into_iter()
        .map(|k| k.begriff)
        .collect();
    assert_eq!(karten, liste(&begriffe));
}

#[then(expr = "die Karte {string} hat die Definition {string} und das Beispiel {string}")]
async fn karte_inhalt(w: &mut Welt, begriff: String, definition: String, beispiel: String) {
    let k = w.speicher.karte(w.karte(&begriff)).await.unwrap().unwrap();
    assert_eq!((k.definition, k.beispiele), (definition, beispiel));
}

#[then(expr = "die Karte {string} hat dieselbe Nummer wie vorher")]
async fn gleiche_nummer(w: &mut Welt, begriff: String) {
    assert_eq!(
        w.einspielen.nummern.get(&begriff),
        Some(&w.karte(&begriff)),
        "Nummer von {begriff}"
    );
}

#[then(expr = "die Karte {string} hat {int} Antworten")]
async fn antworten_der_karte(w: &mut Welt, begriff: String, anzahl: usize) {
    let bestand = w
        .speicher
        .einspielbestand("Green Line", "1")
        .await
        .unwrap()
        .unwrap();
    let karte = bestand
        .kapitel
        .iter()
        .flat_map(|k| &k.bloecke)
        .flat_map(|b| &b.karten)
        .find(|k| k.felder.begriff == begriff)
        .unwrap();
    assert_eq!(karte.antworten, anzahl);
}

#[then(
    expr = "das Buch {string} Band {string} gehört zum Schulfach {string} und zur Jahrgangsstufe {int}"
)]
async fn buch_einordnung(w: &mut Welt, name: String, band: String, fach: String, stufe: i64) {
    let buch = w
        .speicher
        .sicherungsinhalt()
        .await
        .unwrap()
        .into_iter()
        .find(|b| b.name == name && b.band == band)
        .expect("Buch fehlt");
    assert_eq!(
        (buch.schulfach.as_deref(), buch.jahrgangsstufe),
        (Some(fach.as_str()), Some(stufe))
    );
    let karten = w
        .speicher
        .offline_karten(&w.bloecke.values().copied().collect::<Vec<_>>())
        .await
        .unwrap();
    assert!(karten.iter().all(|k| k.tags == "[]"));
}

#[then(expr = "das Importprotokoll meldet {string}")]
async fn protokoll(w: &mut Welt, text: String) {
    let p = w.speicher.protokolle().unwrap();
    assert_eq!(p.last().map(|p| p.nachricht.as_str()), Some(text.as_str()));
}

#[then("das Importprotokoll ist leer")]
async fn protokoll_leer(w: &mut Welt) {
    assert!(w.speicher.protokolle().unwrap().is_empty());
}

#[then(
    expr = "ist die Vorschau veraltet und zeigt jetzt {int} neue, {int} geänderte, {int} unveränderte und {int} fehlende Karten"
)]
async fn veraltet(w: &mut Welt, neu: usize, geaendert: usize, gleich: usize, fehlt: usize) {
    let Some(Einspielausgang::Veraltet(v)) = &w.einspielen.ausgang else {
        panic!("nicht veraltet: {:?}", w.einspielen.ausgang);
    };
    let z = zaehlen(&v.plan);
    assert_eq!(
        (
            z.karten_neu,
            z.karten_geaendert,
            z.karten_unveraendert,
            z.karten_fehlend
        ),
        (neu, geaendert, gleich, fehlt)
    );
}

#[then("scheitert das Einspielen")]
async fn gescheitert(w: &mut Welt) {
    assert!(w.einspielen.fehler.is_some());
}

#[then(expr = "lautet der Fehler {string}")]
async fn fehlertext(w: &mut Welt, text: String) {
    let f = w.einspielen.fehler.clone().unwrap_or_default();
    assert_eq!(f, text);
    assert!(!f.contains("geheim"));
}
