//! Domänen-Szenarien aus `features/domaene/` gegen die Domain mit dem Speicher-Adapter, ohne
//! Datenbank und ohne HTTP. Die Steps sind dünn: parsen, Anwendungsfall über die Fassade
//! aufrufen, Zustand prüfen. Was noch kein Port anlegen kann (Lernstoff, Konten), legt der
//! Speicher unter „Vorbereiten“ an.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{Days, NaiveDate};
use cucumber::gherkin::Step;
use cucumber::{World, given, then, when};
use karteikarten_db_memory::Speicher;
use karteikarten_domain::abfrage::{Auswahlergebnis, Lernsitzung};
use karteikarten_domain::anwendung::auswertung::Startseite;
use karteikarten_domain::anwendung::blockauswahl::{Auswahlfilter, Profilergebnis};
use karteikarten_domain::anwendung::fassade::Anwendung;
use karteikarten_domain::anwendung::lernen::{
    Abfrage, Abfragekarte, Kartenauswahl, Kombiniert, Testabfrage, Tippergebnis,
};
use karteikarten_domain::anwendung::uebungssets::{Testpflege, Uebernahme, Ziel};
use karteikarten_domain::id::{
    BenutzerId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId, TestId,
};
use karteikarten_domain::leitner::{Kartenstand, Stufe};
use karteikarten_domain::lernmodus::Lernmodus;
use karteikarten_domain::lernstoff::Lernblock;
use karteikarten_domain::ports::{Konten, Lernstand, Lernstoff, Uebungssets, Umwelt};
use karteikarten_umwelt_test::TestUmwelt;

#[path = "domaene_einspielen.rs"]
mod einspielen;

/// „Heute“ der Szenarien.
fn start() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
}

#[derive(Debug, World)]
#[world(init = Self::neu)]
struct Welt {
    speicher: Arc<Speicher>,
    umwelt: Arc<TestUmwelt>,
    konten: HashMap<String, BenutzerId>,
    bloecke: HashMap<String, LernblockId>,
    karten: HashMap<String, KarteId>,
    faecher: HashMap<String, SchulfachId>,
    buecher: HashMap<String, LehrwerkId>,
    stufen: HashMap<i64, JahrgangsstufeId>,
    tests: HashMap<String, TestId>,
    ich: Option<BenutzerId>,
    sitzungen: HashMap<BenutzerId, Lernsitzung>,
    abfrage: Option<Abfrage>,
    kombiniert: Option<Kombiniert>,
    testabfrage: Option<Testabfrage>,
    karte_fehlt: bool,
    tipp: Option<Tippergebnis>,
    auswahl: Option<Auswahlergebnis>,
    kartenauswahl: Option<Kartenauswahl>,
    meldung: Option<String>,
    uebernahme: Option<Uebernahme>,
    startseite: Option<Startseite>,
    profil: Option<Profilergebnis>,
    einspielen: einspielen::Zustand,
}

impl Welt {
    fn neu() -> Self {
        Self {
            speicher: Arc::new(Speicher::neu()),
            umwelt: Arc::new(TestUmwelt::am(start())),
            konten: HashMap::new(),
            bloecke: HashMap::new(),
            karten: HashMap::new(),
            faecher: HashMap::new(),
            buecher: HashMap::new(),
            stufen: HashMap::new(),
            tests: HashMap::new(),
            ich: None,
            sitzungen: HashMap::new(),
            abfrage: None,
            kombiniert: None,
            testabfrage: None,
            karte_fehlt: false,
            tipp: None,
            auswahl: None,
            kartenauswahl: None,
            meldung: None,
            uebernahme: None,
            startseite: None,
            profil: None,
            einspielen: einspielen::Zustand::default(),
        }
    }

    fn app(&self) -> Anwendung<Speicher, TestUmwelt> {
        Anwendung::neu(Arc::clone(&self.speicher), Arc::clone(&self.umwelt))
    }

    fn konto(&self, name: &str) -> BenutzerId {
        *self
            .konten
            .get(name)
            .unwrap_or_else(|| panic!("kein Konto {name}"))
    }

    fn ich(&self) -> BenutzerId {
        self.ich.expect("kein angemeldetes Konto")
    }

    fn block(&self, name: &str) -> LernblockId {
        *self
            .bloecke
            .get(name)
            .unwrap_or_else(|| panic!("kein Block {name}"))
    }

    fn karte(&self, begriff: &str) -> KarteId {
        *self
            .karten
            .get(begriff)
            .unwrap_or_else(|| panic!("keine Karte {begriff}"))
    }

    fn test(&self, name: &str) -> TestId {
        *self
            .tests
            .get(name)
            .unwrap_or_else(|| panic!("kein Test {name}"))
    }

    fn sitzung(&mut self) -> Lernsitzung {
        let ich = self.ich();
        self.sitzungen.remove(&ich).unwrap_or_default()
    }

    fn sitzung_zurueck(&mut self, s: Lernsitzung) {
        let ich = self.ich();
        self.sitzungen.insert(ich, s);
    }

    fn karten_liste(&self, text: &str) -> Vec<KarteId> {
        liste(text).iter().map(|b| self.karte(b)).collect()
    }

    fn block_liste(&self, text: &str) -> Vec<LernblockId> {
        liste(text).iter().map(|b| self.block(b)).collect()
    }

    fn gezeigt(&self) -> &Abfragekarte {
        let abfrage = match (&self.abfrage, &self.testabfrage) {
            (Some(a), _) => a,
            (None, Some(Testabfrage::Abfrage { abfrage, .. })) => abfrage,
            _ => panic!("keine Abfrage"),
        };
        match abfrage {
            Abfrage::Karte(k) => k,
            andere => panic!("keine Karte gezeigt: {andere:?}"),
        }
    }

    fn block_anlegen(
        &mut self,
        name: &str,
        schulfach: Option<SchulfachId>,
        stufe: Option<JahrgangsstufeId>,
        bidirektional: bool,
    ) {
        let id = self
            .speicher
            .lernblock_anlegen(Lernblock {
                id: LernblockId::from_trusted(0),
                name: name.into(),
                schulfach,
                jahrgangsstufe: stufe,
                einheit: None,
                bidirektional,
                vorderseite: None,
                rueckseite: None,
                beschreibung: String::new(),
                lehrbuch: String::new(),
            })
            .unwrap();
        self.bloecke.insert(name.into(), id);
    }

    async fn antworten(&mut self, begriff: &str, richtig: bool, modus: &str) {
        let karte = self.karte(begriff);
        self.umwelt.vorstellen(1);
        let r = self
            .app()
            .antwort_verbuchen(self.ich(), karte, richtig, modus)
            .await
            .unwrap();
        assert!(r.is_some(), "Karte {begriff} nicht gefunden");
    }
}

fn liste(text: &str) -> Vec<String> {
    text.split(',')
        .map(|n| n.trim().to_string())
        .filter(|n| !n.is_empty())
        .collect()
}

fn tabelle(step: &Step) -> Vec<HashMap<String, String>> {
    let rows = &step.table.as_ref().expect("Tabelle fehlt").rows;
    let kopf = &rows[0];
    rows[1..]
        .iter()
        .map(|r| kopf.iter().cloned().zip(r.iter().cloned()).collect())
        .collect()
}

fn modus(text: &str) -> Lernmodus {
    Lernmodus::aus_schluessel(text).unwrap_or_else(|| panic!("kein Modus {text}"))
}

// --- Angenommen: Bestand ---------------------------------------------------------------------

#[given(expr = "es gibt das Konto {string}")]
async fn konto(w: &mut Welt, name: String) {
    let id = w.speicher.benutzer_anlegen(&name, false).unwrap();
    w.konten.insert(name, id);
}

#[given(expr = "es gibt den Mitarbeiter {string}")]
async fn mitarbeiter(w: &mut Welt, name: String) {
    let id = w.speicher.benutzer_anlegen(&name, true).unwrap();
    w.konten.insert(name, id);
}

#[given(expr = "ich bin {string}")]
async fn ich_bin(w: &mut Welt, name: String) {
    w.ich = Some(w.konto(&name));
}

#[given(expr = "es gibt das Schulfach {string}")]
async fn schulfach(w: &mut Welt, name: String) {
    let id = w.speicher.schulfach_anlegen(&name).unwrap();
    w.faecher.insert(name, id);
}

#[given(expr = "es gibt die Jahrgangsstufe {int}")]
async fn jahrgangsstufe(w: &mut Welt, stufe: i64) {
    let id = w.speicher.jahrgangsstufe_anlegen(stufe, "").unwrap();
    w.stufen.insert(stufe, id);
}

#[given(expr = "es gibt das Buch {string} im Schulfach {string}")]
async fn buch(w: &mut Welt, name: String, fach: String) {
    let fach = w.faecher[&fach];
    let id = w.speicher.lehrwerk_anlegen(&name, "", Some(fach)).unwrap();
    w.buecher.insert(name, id);
}

#[given(expr = "es gibt den Lernblock {string}")]
async fn lernblock(w: &mut Welt, name: String) {
    w.block_anlegen(&name, None, None, false);
}

#[given(expr = "es gibt den beidseitigen Lernblock {string}")]
async fn lernblock_beidseitig(w: &mut Welt, name: String) {
    w.block_anlegen(&name, None, None, true);
}

#[given(expr = "es gibt den Lernblock {string} im Schulfach {string}")]
async fn lernblock_im_fach(w: &mut Welt, name: String, fach: String) {
    let fach = w.faecher[&fach];
    w.block_anlegen(&name, Some(fach), None, false);
}

#[given(expr = "es gibt den Lernblock {string} in der Jahrgangsstufe {int}")]
async fn lernblock_in_stufe(w: &mut Welt, name: String, stufe: i64) {
    let stufe = w.stufen[&stufe];
    w.block_anlegen(&name, None, Some(stufe), false);
}

#[given(expr = "der Lernblock {string} enthält die Karten:")]
async fn karten(w: &mut Welt, block: String, step: &Step) {
    let block = w.block(&block);
    for zeile in tabelle(step) {
        let id = w
            .speicher
            .karte_anlegen(block, &zeile["Begriff"], &zeile["Definition"])
            .unwrap();
        w.karten.insert(zeile["Begriff"].clone(), id);
    }
}

#[given(
    expr = "die Karte {string} steht für {string} in Stufe {int} und ist in {int} Tagen fällig"
)]
async fn stand_setzen(w: &mut Welt, karte: String, konto: String, stufe: i64, tage: i64) {
    let tag = start() + chrono::TimeDelta::days(tage);
    let stand = Kartenstand {
        benutzer: w.konto(&konto),
        karte: w.karte(&karte),
        stufe: Stufe::parse(stufe).unwrap(),
        naechste_wiederholung: tag,
    };
    w.speicher.kartenstaende_speichern(&[stand]).await.unwrap();
}

#[given(expr = "das Konto {string} hat den Lernblock {string} gewählt")]
async fn gewaehlt(w: &mut Welt, konto: String, block: String) {
    let konto = w.konto(&konto);
    let block = w.block(&block);
    w.speicher
        .blockwahl_aendern(konto, &[block], &[])
        .await
        .unwrap();
}

#[given(expr = "ich habe den Modus {string} gewählt")]
async fn modus_gewaehlt(w: &mut Welt, schluessel: String) {
    w.speicher
        .bevorzugten_modus_setzen(w.ich(), modus(&schluessel))
        .await
        .unwrap();
}

#[given(expr = "{string} hat zuletzt vor {int} Tagen gelernt, Serie {int}")]
async fn serie_setzen(w: &mut Welt, konto: String, tage: u64, serie: i64) {
    let tag = start().checked_sub_days(Days::new(tage)).unwrap();
    w.speicher
        .serie_setzen(w.konto(&konto), serie, Some(tag))
        .unwrap();
}

#[given(expr = "es gibt den Test {string} von {string}")]
async fn test_vorhanden(w: &mut Welt, name: String, konto: String) {
    let r = w
        .app()
        .test_anlegen(w.konto(&konto), &name, "")
        .await
        .unwrap();
    let Testpflege::Gespeichert(id) = r else {
        panic!("Test {name} nicht angelegt: {r:?}");
    };
    w.tests.insert(name, id);
}

#[given("es ist der nächste Tag")]
async fn naechster_tag(w: &mut Welt) {
    w.umwelt.vorstellen(24 * 3600);
}

// --- Wenn: Lernen ----------------------------------------------------------------------------

#[given(regex = r#"^ich die Karte "([^"]*)" (richtig|falsch) beantworte$"#)]
#[when(regex = r#"^ich die Karte "([^"]*)" (richtig|falsch) beantworte$"#)]
async fn beantworten(w: &mut Welt, karte: String, wie: String) {
    w.antworten(&karte, wie == "richtig", "klassisch").await;
}

#[when(regex = r#"^ich die Karte "([^"]*)" (richtig|falsch) im Modus "([^"]*)" beantworte$"#)]
async fn beantworten_im_modus(w: &mut Welt, karte: String, wie: String, modus: String) {
    w.antworten(&karte, wie == "richtig", &modus).await;
}

#[when("ich eine unbekannte Karte beantworte")]
async fn unbekannte_karte(w: &mut Welt) {
    let r = w
        .app()
        .antwort_verbuchen(w.ich(), KarteId::from_trusted(999_999), true, "klassisch")
        .await
        .unwrap();
    w.karte_fehlt = r.is_none();
}

#[when(regex = r#"^ich die gezeigte Karte (richtig|falsch) beantworte$"#)]
async fn gezeigte_beantworten(w: &mut Welt, wie: String) {
    let begriff = w.gezeigt().karte.begriff.clone();
    w.antworten(&begriff, wie == "richtig", "klassisch").await;
}

#[when(regex = r#"^ich "([^"]*)" zur Karte "([^"]*)" +(rückwärts +)?tippe$"#)]
async fn tippen(w: &mut Welt, eingabe: String, karte: String, rueckwaerts: String) {
    let karte = w.karte(&karte);
    w.umwelt.vorstellen(1);
    w.tipp = w
        .app()
        .tipp_antwort(w.ich(), karte, &eingabe, !rueckwaerts.is_empty())
        .await
        .unwrap();
}

#[given(regex = r#"^ich den Lernblock "([^"]*)" im Modus "([^"]*)" (rückwärts )?abfrage$"#)]
#[when(regex = r#"^ich den Lernblock "([^"]*)" im Modus "([^"]*)" (rückwärts )?abfrage$"#)]
async fn block_abfragen(w: &mut Welt, block: String, m: String, rueckwaerts: String) {
    let block = w.block(&block);
    let mut s = w.sitzung();
    let r = w
        .app()
        .block_abfragen(w.ich(), block, modus(&m), !rueckwaerts.is_empty(), &mut s)
        .await
        .unwrap()
        .expect("Block fehlt");
    w.sitzung_zurueck(s);
    w.abfrage = Some(r.abfrage);
}

#[when(expr = "ich die Blöcke {string} zusammen im Modus {string} abfrage")]
async fn kombiniert_abfragen(w: &mut Welt, bloecke: String, m: String) {
    let ids = w.block_liste(&bloecke);
    let mut s = w.sitzung();
    let r = w
        .app()
        .kombiniert_abfragen(w.ich(), &ids, modus(&m), &mut s)
        .await
        .unwrap();
    w.sitzung_zurueck(s);
    w.kombiniert = Some(r);
}

#[when(expr = "ich den Test {string} im Modus {string} abfrage")]
async fn test_abfragen(w: &mut Welt, test: String, m: String) {
    let test = w.test(&test);
    let mut s = w.sitzung();
    let r = w
        .app()
        .test_abfragen(w.ich(), test, &m, &mut s)
        .await
        .unwrap()
        .expect("Test fehlt");
    w.sitzung_zurueck(s);
    w.testabfrage = Some(r);
}

#[given(expr = "ich im Lernblock {string} die Karten {string} auswähle")]
#[when(expr = "ich im Lernblock {string} die Karten {string} auswähle")]
async fn auswaehlen(w: &mut Welt, block: String, karten: String) {
    let block = w.block(&block);
    let ids = w.karten_liste(&karten);
    let mut s = w.sitzung();
    let r = w
        .app()
        .kartenauswahl_setzen(block, &ids, &mut s)
        .await
        .unwrap();
    w.sitzung_zurueck(s);
    w.auswahl = r;
}

#[when(expr = "ich die Kartenauswahl des Lernblocks {string} nur mit Problemkarten öffne")]
async fn kartenauswahl_oeffnen(w: &mut Welt, block: String) {
    let block = w.block(&block);
    let s = w.sitzung();
    w.kartenauswahl = w
        .app()
        .kartenauswahl(w.ich(), block, true, &s)
        .await
        .unwrap();
    w.sitzung_zurueck(s);
}

#[when(expr = "ich den Lernblock {string} zurücksetze")]
async fn block_zuruecksetzen(w: &mut Welt, block: String) {
    let block = w.block(&block);
    let s = w.sitzung();
    w.app()
        .block_zuruecksetzen(w.ich(), block, &s)
        .await
        .unwrap()
        .expect("Block fehlt");
    w.sitzung_zurueck(s);
}

#[when(expr = "ich die Blöcke {string} zusammen zurücksetze")]
async fn kombiniert_zuruecksetzen(w: &mut Welt, bloecke: String) {
    let ids = w.block_liste(&bloecke);
    w.app()
        .kombiniert_zuruecksetzen(w.ich(), &ids)
        .await
        .unwrap();
}

#[when(expr = "ich den Test {string} zurücksetze")]
async fn test_zuruecksetzen(w: &mut Welt, test: String) {
    let test = w.test(&test);
    w.app()
        .test_zuruecksetzen(w.ich(), test)
        .await
        .unwrap()
        .expect("Test fehlt");
}

#[when(expr = "ich am Lernblock {string} den Modus {string} wähle")]
async fn modus_waehlen(w: &mut Welt, block: String, schluessel: String) {
    let block = w.block(&block);
    w.app()
        .modus_waehlen(w.ich(), block, &schluessel)
        .await
        .unwrap()
        .expect("Block fehlt");
}

// --- Wenn: Tests, Startseite, Auswahl, Profil -------------------------------------------------

#[when(expr = "ich den Test {string} anlege")]
async fn test_anlegen(w: &mut Welt, name: String) {
    match w.app().test_anlegen(w.ich(), &name, "").await.unwrap() {
        Testpflege::Gespeichert(id) => {
            w.tests.insert(name, id);
        }
        Testpflege::OhneNamen => w.meldung = Some("ohne Namen".into()),
        Testpflege::NameVergeben(n) => w.meldung = Some(format!("„{n}“ gibt es schon.")),
    }
}

#[when(expr = "ich den Test {string} lösche")]
async fn test_loeschen(w: &mut Welt, name: String) {
    let test = w.test(&name);
    let r = w.app().test_loeschen(w.ich(), test).await.unwrap();
    assert_eq!(r.as_deref(), Some(name.as_str()));
}

#[given(expr = "ich aus dem Lernblock {string} die Karten {string} in den Test {string} übernehme")]
#[when(expr = "ich aus dem Lernblock {string} die Karten {string} in den Test {string} übernehme")]
async fn uebernehmen(w: &mut Welt, block: String, karten: String, test: String) {
    let block = w.block(&block);
    let ids = w.karten_liste(&karten);
    let ziel = Ziel::Vorhanden(w.test(&test));
    w.uebernahme = Some(
        w.app()
            .karten_uebernehmen(w.ich(), block, &ids, ziel)
            .await
            .unwrap(),
    );
}

#[when(
    expr = "ich aus dem Lernblock {string} die Karten {string} in den neuen Test {string} übernehme"
)]
async fn uebernehmen_neu(w: &mut Welt, block: String, karten: String, test: String) {
    let block = w.block(&block);
    let ids = w.karten_liste(&karten);
    let r = w
        .app()
        .karten_uebernehmen(w.ich(), block, &ids, Ziel::Neu(test.clone()))
        .await
        .unwrap();
    if let Uebernahme::Uebernommen { test: id, .. } = &r {
        w.tests.insert(test, *id);
    }
    w.uebernahme = Some(r);
}

#[when(expr = "ich die Karte {string} aus dem Test {string} nehme")]
async fn herausnehmen(w: &mut Welt, karte: String, test: String) {
    let (karte, test) = (w.karte(&karte), w.test(&test));
    w.app()
        .karte_herausnehmen(w.ich(), test, karte)
        .await
        .unwrap()
        .expect("Test oder Karte fehlt");
}

#[when("ich die Startseite öffne")]
async fn startseite(w: &mut Welt) {
    w.startseite = Some(w.app().startseite(w.ich(), None).await.unwrap());
}

#[when(expr = "ich die Startseite mit dem Schulfach {string} öffne")]
async fn startseite_gefiltert(w: &mut Welt, fach: String) {
    let fach = w.faecher[&fach];
    w.startseite = Some(w.app().startseite(w.ich(), Some(fach)).await.unwrap());
}

#[when(expr = "ich die Blöcke {string} wähle, sichtbar waren {string}")]
async fn blockwahl(w: &mut Welt, gewaehlt: String, sichtbar: String) {
    let (g, s) = (w.block_liste(&gewaehlt), w.block_liste(&sichtbar));
    w.app().blockwahl_speichern(w.ich(), &g, &s).await.unwrap();
}

#[given(expr = "ich speichere im Profil die Jahrgangsstufe {int}")]
async fn profil_stufe(w: &mut Welt, stufe: i64) {
    let id = w.stufen[&stufe].to_string();
    let r = w
        .app()
        .profil_speichern(w.ich(), "", "", &id)
        .await
        .unwrap();
    assert_eq!(r, Profilergebnis::Gespeichert);
}

#[when(expr = "ich im Profil den Namen {string} {string} und die Jahrgangsstufe {int} speichere")]
async fn profil_name(w: &mut Welt, vorname: String, nachname: String, stufe: i64) {
    let id = w.stufen[&stufe].to_string();
    w.profil = Some(
        w.app()
            .profil_speichern(w.ich(), &vorname, &nachname, &id)
            .await
            .unwrap(),
    );
}

#[when(expr = "ich im Profil die Jahrgangsstufe {string} speichere")]
async fn profil_text(w: &mut Welt, wert: String) {
    w.profil = Some(
        w.app()
            .profil_speichern(w.ich(), "", "", &wert)
            .await
            .unwrap(),
    );
}

// --- Dann ------------------------------------------------------------------------------------

#[then(expr = "die Karte {string} steht für {string} in Stufe {int} und ist in {int} Tagen fällig")]
async fn stand_pruefen(w: &mut Welt, karte: String, konto: String, stufe: u8, tage: i64) {
    let staende = w
        .speicher
        .kartenstaende(w.konto(&konto), &[w.karte(&karte)])
        .await
        .unwrap();
    let stand = staende
        .first()
        .unwrap_or_else(|| panic!("kein Stand für {karte}"));
    assert_eq!(stand.stufe.get(), stufe, "Stufe von {karte}");
    assert_eq!(
        (stand.naechste_wiederholung - w.umwelt.heute()).num_days(),
        tage,
        "Fälligkeit von {karte}"
    );
}

#[then(expr = "die Karte {string} hat für {string} keinen Lernstand")]
async fn kein_stand(w: &mut Welt, karte: String, konto: String) {
    let staende = w
        .speicher
        .kartenstaende(w.konto(&konto), &[w.karte(&karte)])
        .await
        .unwrap();
    assert!(staende.is_empty(), "{karte} hat einen Stand: {staende:?}");
}

#[then(expr = "{string} hat {int} Antworten, davon {int} richtige")]
async fn antworten_gesamt(w: &mut Welt, konto: String, gelernt: i64, richtig: i64) {
    let s = w.speicher.benutzerstatistik(w.konto(&konto)).await.unwrap();
    assert_eq!((s.gesamt_gelernt, s.gesamt_richtig), (gelernt, richtig));
    let alle: Vec<KarteId> = w.karten.values().copied().collect();
    let e = w
        .speicher
        .lernergebnisse(w.konto(&konto), &alle)
        .await
        .unwrap();
    assert_eq!(e.len() as i64, gelernt);
    assert_eq!(e.iter().filter(|e| e.richtig).count() as i64, richtig);
}

#[then(
    expr = "die Tagesstatistik von {string} im Lernblock {string} zählt {int} gelernte, {int} richtige und {int} falsche"
)]
async fn tagesstatistik(w: &mut Welt, konto: String, block: String, g: i64, r: i64, f: i64) {
    let tage = w
        .speicher
        .tagesstatistiken(w.konto(&konto), w.block(&block), w.umwelt.heute())
        .await
        .unwrap();
    let t = tage.first().expect("keine Tagesstatistik");
    assert_eq!((t.gelernt, t.richtig, t.falsch), (g, r, f));
}

#[then(expr = "die Serie von {string} ist {int}")]
async fn serie(w: &mut Welt, konto: String, erwartet: i64) {
    let s = w.speicher.benutzerstatistik(w.konto(&konto)).await.unwrap();
    assert_eq!(s.streak, erwartet);
}

#[then(expr = "die letzte Antwort von {string} hat den Modus {string}")]
async fn letzter_modus(w: &mut Welt, konto: String, modus: String) {
    let alle: Vec<KarteId> = w.karten.values().copied().collect();
    let e = w
        .speicher
        .lernergebnisse(w.konto(&konto), &alle)
        .await
        .unwrap();
    assert_eq!(e.last().map(|e| e.modus.as_str()), Some(modus.as_str()));
}

#[then("gibt es die Karte nicht")]
async fn karte_fehlt(w: &mut Welt) {
    assert!(w.karte_fehlt);
}

#[then(expr = "das Prüfergebnis ist {string}, zählt als {string}, Lösung {string}")]
async fn pruefergebnis(w: &mut Welt, ergebnis: String, richtig: String, loesung: String) {
    let t = w.tipp.as_ref().expect("keine Tipp-Antwort");
    assert_eq!(t.ergebnis.schluessel(), ergebnis);
    assert_eq!(t.richtig, richtig == "ja");
    assert_eq!(t.loesung, loesung);
}

#[then(expr = "startet der Lernblock {string} im Modus {string}")]
async fn startmodus(w: &mut Welt, block: String, schluessel: String) {
    let m = w
        .app()
        .startmodus(w.ich(), w.block(&block))
        .await
        .unwrap()
        .expect("Block fehlt");
    assert_eq!(m.schluessel(), schluessel);
}

#[then(expr = "der bevorzugte Modus von {string} ist {string}")]
async fn bevorzugter_modus(w: &mut Welt, konto: String, schluessel: String) {
    let s = w.speicher.benutzerstatistik(w.konto(&konto)).await.unwrap();
    assert_eq!(s.modus().schluessel(), schluessel);
}

#[then(expr = "am Lernblock {string} sind die Modi {string} möglich")]
async fn modi_moeglich(w: &mut Welt, block: String, modi: String) {
    let (_, wahl) = w
        .app()
        .modusauswahl(w.ich(), w.block(&block))
        .await
        .unwrap()
        .expect("Block fehlt");
    let moeglich: Vec<String> = wahl
        .iter()
        .filter(|m| m.moeglich)
        .map(|m| m.modus.schluessel().to_string())
        .collect();
    assert_eq!(moeglich, liste(&modi));
}

#[then(expr = "kann {string} nicht alles zusammen lernen")]
async fn nicht_alles(w: &mut Welt, konto: String) {
    assert!(
        w.app()
            .alles_lernen(w.konto(&konto))
            .await
            .unwrap()
            .is_none()
    );
}

#[then(expr = "lernt {string} alles zusammen im Modus {string}")]
async fn alles(w: &mut Welt, konto: String, schluessel: String) {
    let (m, _) = w
        .app()
        .alles_lernen(w.konto(&konto))
        .await
        .unwrap()
        .expect("keine Blöcke");
    assert_eq!(m.schluessel(), schluessel);
}

#[then(expr = "die Abfrage zeigt die Karte {string}")]
async fn zeigt_karte(w: &mut Welt, begriff: String) {
    assert_eq!(w.gezeigt().karte.begriff, begriff);
}

#[then(expr = "die Abfrage zeigt eine Karte mit Stufe {int}")]
async fn zeigt_stufe(w: &mut Welt, stufe: u8) {
    assert_eq!(w.gezeigt().stand.stufe.get(), stufe);
}

#[then(expr = "es sind noch {int} Karten fällig")]
async fn verbleibend(w: &mut Welt, anzahl: usize) {
    assert_eq!(w.gezeigt().verbleibend, anzahl);
}

#[then("die Abfrage ist fertig")]
async fn fertig(w: &mut Welt) {
    assert_eq!(w.abfrage, Some(Abfrage::Fertig));
}

#[then("die Abfrage führt zurück zur Blockseite")]
async fn nur_beidseitig(w: &mut Welt) {
    assert_eq!(w.abfrage, Some(Abfrage::NurBeidseitig));
}

#[then("die Abfrage braucht mehr Karten")]
async fn zu_wenig(w: &mut Welt) {
    assert_eq!(w.abfrage, Some(Abfrage::ZuWenigKarten));
}

#[then("die Abfrage fragt nach dem Begriff")]
async fn fragt_begriff(w: &mut Welt) {
    let k = w.gezeigt();
    assert!(!k.rueckwaerts);
    assert_eq!(k.frage, k.karte.begriff);
}

#[then(expr = "die Abfrage fragt {string}")]
async fn fragt(w: &mut Welt, frage: String) {
    let k = w.gezeigt();
    assert!(k.rueckwaerts);
    assert_eq!(k.frage, frage);
}

#[then(expr = "die Abfrage bietet {int} Antworten, eine davon richtig")]
async fn optionen(w: &mut Welt, anzahl: usize) {
    let k = w.gezeigt();
    assert_eq!(k.optionen.len(), anzahl);
    let richtig: Vec<_> = k.optionen.iter().filter(|o| o.korrekt).collect();
    assert_eq!(richtig.len(), 1);
    assert_eq!(richtig[0].text, k.karte.definition);
}

#[then(expr = "die Leiste steht bei {int} von {int}")]
async fn leiste(w: &mut Welt, erledigt: usize, gesamt: usize) {
    let f = w.gezeigt().fortschritt;
    assert_eq!((f.erledigt, f.gesamt), (erledigt, gesamt));
}

#[then(expr = "die Auswahl ist gespeichert mit {int} von {int} Karten")]
async fn auswahl_gespeichert(w: &mut Welt, gewaehlt: usize, von: usize) {
    assert_eq!(
        w.auswahl,
        Some(Auswahlergebnis::Gespeichert { gewaehlt, von })
    );
}

#[then("die Auswahl ist aufgehoben")]
async fn auswahl_aufgehoben(w: &mut Welt) {
    assert_eq!(w.auswahl, Some(Auswahlergebnis::Aufgehoben));
    let ich = w.ich();
    assert!(
        w.sitzungen
            .get(&ich)
            .is_none_or(|s| s.kartenauswahl.is_empty())
    );
}

#[then("die Auswahl wird abgewiesen")]
async fn auswahl_abgewiesen(w: &mut Welt) {
    assert_eq!(w.auswahl, Some(Auswahlergebnis::KeineKarte));
}

#[then(expr = "die Kartenauswahl zeigt Stufe {int} mit {string} und Stufe {int} mit {string}")]
async fn kartenauswahl_gruppen(w: &mut Welt, s1: u8, k1: String, s2: u8, k2: String) {
    let a = w.kartenauswahl.as_ref().expect("keine Kartenauswahl");
    let gruppen: Vec<(u8, Vec<String>)> = a
        .gruppen
        .iter()
        .map(|g| {
            (
                g.stufe.get(),
                g.karten.iter().map(|k| k.karte.begriff.clone()).collect(),
            )
        })
        .collect();
    assert_eq!(gruppen, vec![(s1, liste(&k1)), (s2, liste(&k2))]);
}

#[then(expr = "in der Kartenauswahl sind {string} gewählt")]
async fn kartenauswahl_gewaehlt(w: &mut Welt, karten: String) {
    let a = w.kartenauswahl.as_ref().expect("keine Kartenauswahl");
    let gewaehlt: Vec<String> = a
        .gruppen
        .iter()
        .flat_map(|g| g.karten.iter())
        .filter(|k| k.gewaehlt)
        .map(|k| k.karte.begriff.clone())
        .collect();
    assert_eq!(gewaehlt, liste(&karten));
}

#[then(expr = "die kombinierte Abfrage umfasst die Blöcke {string}")]
async fn kombiniert_bloecke(w: &mut Welt, bloecke: String) {
    let Some(Kombiniert::Abfrage { bloecke: b, .. }) = &w.kombiniert else {
        panic!("keine kombinierte Abfrage: {:?}", w.kombiniert);
    };
    let namen: Vec<String> = b.iter().map(|e| e.block.name.clone()).collect();
    assert_eq!(namen, liste(&bloecke));
}

#[then("die kombinierte Abfrage hat keine Blöcke")]
async fn kombiniert_leer(w: &mut Welt) {
    assert_eq!(w.kombiniert, Some(Kombiniert::KeineBloecke));
}

#[then(expr = "{string} hat die Tests {string}")]
async fn tests_des_kontos(w: &mut Welt, konto: String, namen: String) {
    let tests = w.speicher.tests(w.konto(&konto)).await.unwrap();
    let liste_ist: Vec<String> = tests.into_iter().map(|t| t.name).collect();
    assert_eq!(liste_ist, liste(&namen));
}

#[then(expr = "die Meldung ist {string}")]
async fn meldung(w: &mut Welt, text: String) {
    assert_eq!(w.meldung.as_deref(), Some(text.as_str()));
}

#[then(expr = "der Test {string} ist für {string} unsichtbar")]
async fn unsichtbar(w: &mut Welt, test: String, konto: String) {
    let (test, konto) = (w.test(&test), w.konto(&konto));
    let app = w.app();
    assert!(app.testseite(konto, test).await.unwrap().is_none());
    assert!(app.test_loeschen(konto, test).await.unwrap().is_none());
    assert!(app.testfortschritt(konto, test).await.unwrap().is_none());
    let mut s = Lernsitzung::default();
    assert!(
        app.test_abfragen(konto, test, "klassisch", &mut s)
            .await
            .unwrap()
            .is_none()
    );
}

#[then(expr = "die Übernahme meldet {int} neue Karten")]
async fn uebernahme_dazu(w: &mut Welt, anzahl: usize) {
    let Some(Uebernahme::Uebernommen { dazu, .. }) = &w.uebernahme else {
        panic!("keine Übernahme: {:?}", w.uebernahme);
    };
    assert_eq!(*dazu, anzahl);
}

#[then("die Übernahme findet nichts")]
async fn uebernahme_nichts(w: &mut Welt) {
    assert_eq!(w.uebernahme, Some(Uebernahme::NichtGefunden));
}

#[then(expr = "der Test {string} enthält die Karten {string}")]
async fn test_enthaelt(w: &mut Welt, test: String, karten: String) {
    let id = w.test(&test);
    let alle = w.speicher.tests(w.konto_von_test(id).await).await.unwrap();
    let t = alle.into_iter().find(|t| t.id == id).expect("Test fehlt");
    let mut begriffe: Vec<String> = w
        .speicher
        .karten(&t.karten)
        .await
        .unwrap()
        .into_iter()
        .map(|k| k.begriff)
        .collect();
    begriffe.sort();
    let mut erwartet = liste(&karten);
    erwartet.sort();
    assert_eq!(begriffe, erwartet);
}

impl Welt {
    async fn konto_von_test(&self, id: TestId) -> BenutzerId {
        for konto in self.konten.values() {
            if self.speicher.test(*konto, id).await.unwrap().is_some() {
                return *konto;
            }
        }
        panic!("Test {id} gehört keinem Konto");
    }
}

#[then(expr = "der Lernblock {string} hat {int} Karten")]
async fn block_karten(w: &mut Welt, block: String, anzahl: usize) {
    let k = w.speicher.karten_des_blocks(w.block(&block)).await.unwrap();
    assert_eq!(k.len(), anzahl);
}

#[then(expr = "die Testabfrage geht weiter mit {string}")]
async fn testabfrage_klassisch(w: &mut Welt, schluessel: String) {
    assert_eq!(schluessel, "klassisch");
    assert_eq!(w.testabfrage, Some(Testabfrage::NurKlassisch));
}

#[then(
    expr = "der Fortschritt des Lernblocks {string} hat die Erstversuchsquote {int} bei {int} von {int}"
)]
async fn erstversuch(w: &mut Welt, block: String, quote: i64, richtig: usize, gesamt: usize) {
    let a = w
        .app()
        .block_auswerten(w.ich(), w.block(&block))
        .await
        .unwrap()
        .expect("Block fehlt")
        .auswertung;
    assert_eq!(
        (
            a.erstversuch_quote,
            a.erstversuch_richtig,
            a.erstversuch_gesamt
        ),
        (quote, richtig, gesamt)
    );
}

#[then(expr = "der Fortschritt des Lernblocks {string} nennt die Problemkarten {string}")]
async fn problemkarten(w: &mut Welt, block: String, karten: String) {
    let a = w
        .app()
        .block_auswerten(w.ich(), w.block(&block))
        .await
        .unwrap()
        .expect("Block fehlt")
        .auswertung;
    let namen: Vec<String> = a
        .problemkarten
        .iter()
        .map(|p| p.karte.begriff.clone())
        .collect();
    assert_eq!(namen, liste(&karten));
}

#[then(
    expr = "der Fortschritt des Lernblocks {string} zählt {int} sitzen, {int} in Arbeit, {int} nie geübt, {int} fällig"
)]
async fn kartenzustand(w: &mut Welt, block: String, s: usize, a: usize, n: usize, f: usize) {
    let z = w
        .app()
        .block_auswerten(w.ich(), w.block(&block))
        .await
        .unwrap()
        .expect("Block fehlt")
        .auswertung
        .zustand;
    assert_eq!(
        (z.sitzt, z.in_arbeit, z.nie_geuebt, z.faellig),
        (s, a, n, f)
    );
}

#[then(expr = "die Startseite zeigt {string} mit {string} und {string} mit {string}")]
async fn startseite_zwei(w: &mut Welt, b1: String, t1: String, b2: String, t2: String) {
    let s = w.startseite.as_ref().expect("keine Startseite");
    let zeilen: Vec<(String, String)> = s
        .bloecke
        .iter()
        .map(|z| (z.block.block.name.clone(), z.zustand.titel()))
        .collect();
    assert_eq!(zeilen, vec![(b1, t1), (b2, t2)]);
}

#[then(expr = "die Startseite zeigt {string} mit {string}")]
async fn startseite_eine(w: &mut Welt, block: String, titel: String) {
    let s = w.startseite.as_ref().expect("keine Startseite");
    let zeile = s
        .bloecke
        .iter()
        .find(|z| z.block.block.name == block)
        .expect("Block nicht auf der Startseite");
    assert_eq!(zeile.zustand.titel(), titel);
}

#[then(expr = "die Startseite zählt {int} Karten, davon {int} fällig")]
async fn startseite_zahlen(w: &mut Welt, karten: usize, faellig: usize) {
    let s = w.startseite.as_ref().expect("keine Startseite");
    assert_eq!((s.total_karten, s.total_faellig), (karten, faellig));
}

#[then(expr = "die Startseite zeigt die Blöcke {string}")]
async fn startseite_bloecke(w: &mut Welt, bloecke: String) {
    let s = w.startseite.as_ref().expect("keine Startseite");
    let namen: Vec<String> = s
        .bloecke
        .iter()
        .map(|z| z.block.block.name.clone())
        .collect();
    assert_eq!(namen, liste(&bloecke));
}

#[then(expr = "heute sind {int} richtig und {int} falsch")]
async fn heute_zahlen(w: &mut Welt, richtig: usize, falsch: usize) {
    let s = w.startseite.as_ref().expect("keine Startseite");
    assert_eq!((s.heute_richtig, s.heute_falsch), (richtig, falsch));
}

#[then(expr = "der Fortschritt gliedert in {string}")]
async fn gliederung(w: &mut Welt, faecher: String) {
    let f = w.app().fortschrittsseite(w.ich()).await.unwrap();
    let namen: Vec<String> = f.schulfaecher.iter().map(|g| g.name.clone()).collect();
    assert_eq!(namen, liste(&faecher));
}

#[then(expr = "{string} hat die Blöcke {string} gewählt")]
async fn bloecke_gewaehlt(w: &mut Welt, konto: String, bloecke: String) {
    let ids = w.speicher.gewaehlte_bloecke(w.konto(&konto)).await.unwrap();
    let mut namen: Vec<String> = Vec::new();
    for id in ids {
        if let Some(e) = w.speicher.lernblock(id).await.unwrap() {
            namen.push(e.block.name);
        }
    }
    namen.sort();
    let mut erwartet = liste(&bloecke);
    erwartet.sort();
    assert_eq!(namen, erwartet);
}

async fn auswahl_namen(w: &Welt, filter: Auswahlfilter) -> Vec<String> {
    let a = w.app().blockauswahl(w.ich(), &filter).await.unwrap();
    a.baum
        .iter()
        .flat_map(|b| b.kapitel.iter())
        .flat_map(|k| k.bloecke.iter())
        .map(|e| e.block.block.name.clone())
        .collect()
}

#[then(expr = "die Blockauswahl nur mit gewählten zeigt {string}")]
async fn auswahl_nur_gewaehlte(w: &mut Welt, bloecke: String) {
    let filter = Auswahlfilter {
        nur_ausgewaehlt: true,
        ..Auswahlfilter::default()
    };
    assert_eq!(auswahl_namen(w, filter).await, liste(&bloecke));
}

#[then(expr = "die Blockauswahl ohne Parameter zeigt {string}")]
async fn auswahl_ohne_parameter(w: &mut Welt, bloecke: String) {
    let filter = Auswahlfilter {
        ohne_parameter: true,
        ..Auswahlfilter::default()
    };
    assert_eq!(auswahl_namen(w, filter).await, liste(&bloecke));
}

#[then(expr = "das Konto {string} heißt {string} {string} mit der Jahrgangsstufe {int}")]
async fn profil_pruefen(
    w: &mut Welt,
    konto: String,
    vorname: String,
    nachname: String,
    stufe: i64,
) {
    assert_eq!(w.profil, Some(Profilergebnis::Gespeichert));
    let id = w.konto(&konto);
    let b = w.speicher.benutzer(id).await.unwrap().expect("Konto fehlt");
    assert_eq!((b.vorname, b.nachname), (vorname, nachname));
    let s = w.speicher.benutzerstatistik(id).await.unwrap();
    assert_eq!(s.bevorzugte_jahrgangsstufe, Some(w.stufen[&stufe]));
}

#[then("das Profil meldet eine unbekannte Jahrgangsstufe")]
async fn profil_unbekannt(w: &mut Welt) {
    assert_eq!(w.profil, Some(Profilergebnis::UnbekannteStufe));
}

#[tokio::main]
async fn main() {
    Welt::cucumber()
        .fail_on_skipped()
        .run_and_exit(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../features/domaene"
        ))
        .await;
}
