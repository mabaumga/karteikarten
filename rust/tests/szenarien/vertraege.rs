//! Vertragstests der Bestands-Ports: Jede Port-Methode steckt in mindestens einem Fall. Ein Fall
//! ist eine generische Funktion über `Bestaende + Vorbereiten`; das Makro `faelle!` macht daraus
//! je Adapter einen eigenen Test (`speicher::<fall>`, ab Welle 2 `sqlite::<fall>`). Ein Fall legt
//! seine Daten selbst an (eindeutige Namen) und prüft nur diese.
//!
//! Was kein Port anlegen kann (Lernstoff, Konten), legt `Vorbereiten` je Adapter an.

use std::future::Future;

use chrono::{NaiveDate, NaiveDateTime};
use karteikarten_db_memory::Speicher;
use karteikarten_domain::id::{
    BenutzerId, JahrgangsstufeId, KarteId, LernblockId, SchulfachId, TestId,
};
use karteikarten_domain::leitner::{Kartenstand, Stufe};
use karteikarten_domain::lernmodus::Lernmodus;
use karteikarten_domain::lernstoff::Lernblock;
use karteikarten_domain::ports::{
    Antwortbuchung, Benennung, Bestaende, Ergebnis, Lernergebnis, Tagesstatistik,
};

/// Was ein Fall anlegt, ohne dass es einen Port dafür gibt.
trait Vorbereiten {
    fn neu_schulfach(&self, name: &str) -> impl Future<Output = Ergebnis<SchulfachId>>;
    fn neu_stufe(&self, stufe: i64) -> impl Future<Output = Ergebnis<JahrgangsstufeId>>;
    fn neu_block(
        &self,
        name: &str,
        schulfach: Option<SchulfachId>,
    ) -> impl Future<Output = Ergebnis<LernblockId>>;
    fn neu_karte(
        &self,
        block: LernblockId,
        begriff: &str,
    ) -> impl Future<Output = Ergebnis<KarteId>>;
    fn neu_konto(&self, name: &str) -> impl Future<Output = Ergebnis<BenutzerId>>;
}

impl Vorbereiten for Speicher {
    async fn neu_schulfach(&self, name: &str) -> Ergebnis<SchulfachId> {
        self.schulfach_anlegen(name)
    }
    async fn neu_stufe(&self, stufe: i64) -> Ergebnis<JahrgangsstufeId> {
        self.jahrgangsstufe_anlegen(stufe, "")
    }
    async fn neu_block(&self, name: &str, schulfach: Option<SchulfachId>) -> Ergebnis<LernblockId> {
        self.lernblock_anlegen(Lernblock {
            id: LernblockId::from_trusted(0),
            name: name.into(),
            schulfach,
            jahrgangsstufe: None,
            einheit: None,
            bidirektional: false,
            vorderseite: None,
            rueckseite: None,
        })
    }
    async fn neu_karte(&self, block: LernblockId, begriff: &str) -> Ergebnis<KarteId> {
        self.karte_anlegen(block, begriff, &format!("{begriff}-def"))
    }
    async fn neu_konto(&self, name: &str) -> Ergebnis<BenutzerId> {
        self.benutzer_anlegen(name, false)
    }
}

fn tag(t: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, t).unwrap()
}

fn zeit(t: u32, stunde: u32) -> NaiveDateTime {
    tag(t).and_hms_opt(stunde, 0, 0).unwrap()
}

// --- Fälle -----------------------------------------------------------------------------------

/// Lernstoff: Block mit Einordnung, Listen sortiert, Karten nach Begriff, Fehlendes ist `None`.
async fn lernstoff_lesen<B: Bestaende + Vorbereiten>(b: &B) {
    let fach = b.neu_schulfach("Vertrag-Fach").await.unwrap();
    let stufe = b.neu_stufe(91).await.unwrap();
    let block = b.neu_block("Vertrag-Block-B", Some(fach)).await.unwrap();
    let davor = b.neu_block("Vertrag-Block-A", None).await.unwrap();
    let z = b.neu_karte(block, "zebra").await.unwrap();
    let a = b.neu_karte(block, "affe").await.unwrap();

    let e = b.lernblock(block).await.unwrap().unwrap();
    assert_eq!(e.block.name, "Vertrag-Block-B");
    assert_eq!(e.einordnung.schulfach.map(|f| f.id), Some(fach));
    assert!(
        b.lernblock(LernblockId::from_trusted(987_654))
            .await
            .unwrap()
            .is_none()
    );

    let namen: Vec<LernblockId> = b
        .lernbloecke()
        .await
        .unwrap()
        .into_iter()
        .map(|e| e.block.id)
        .filter(|id| *id == block || *id == davor)
        .collect();
    assert_eq!(namen, vec![davor, block]);

    let karten: Vec<KarteId> = b
        .karten_des_blocks(block)
        .await
        .unwrap()
        .iter()
        .map(|k| k.id)
        .collect();
    assert_eq!(karten, vec![a, z]);
    assert_eq!(b.karte(z).await.unwrap().unwrap().begriff, "zebra");
    assert!(
        b.karte(KarteId::from_trusted(987_654))
            .await
            .unwrap()
            .is_none()
    );
    let auswahl: Vec<KarteId> = b
        .karten(&[z, KarteId::from_trusted(987_654), a])
        .await
        .unwrap()
        .iter()
        .map(|k| k.id)
        .collect();
    assert_eq!(auswahl, vec![a, z]);

    assert!(b.schulfaecher().await.unwrap().iter().any(|f| f.id == fach));
    let stufen = b.jahrgangsstufen().await.unwrap();
    assert!(stufen.windows(2).all(|w| w[0].stufe <= w[1].stufe));
    assert!(stufen.iter().any(|s| s.id == stufe));
}

/// Stände: sichern legt einmal an und gibt danach den vorhandenen, lesen legt nichts an.
async fn kartenstaende<B: Bestaende + Vorbereiten>(b: &B) {
    let konto = b.neu_konto("vertrag-staende").await.unwrap();
    let block = b.neu_block("Vertrag-Staende", None).await.unwrap();
    let k1 = b.neu_karte(block, "eins").await.unwrap();
    let k2 = b.neu_karte(block, "zwei").await.unwrap();

    assert!(b.kartenstaende(konto, &[k1, k2]).await.unwrap().is_empty());
    let neu = b
        .kartenstaende_sichern(konto, &[k2, k1], tag(24))
        .await
        .unwrap();
    assert_eq!(
        neu.iter().map(|s| s.karte).collect::<Vec<_>>(),
        vec![k2, k1]
    );
    assert!(
        neu.iter()
            .all(|s| s.stufe == Stufe::ERSTE && s.naechste_wiederholung == tag(24))
    );

    let geaendert = Kartenstand {
        stufe: Stufe::parse(4).unwrap(),
        naechste_wiederholung: tag(30),
        ..neu[0].clone()
    };
    b.kartenstaende_speichern(std::slice::from_ref(&geaendert))
        .await
        .unwrap();
    let wieder = b
        .kartenstaende_sichern(konto, &[k2], tag(25))
        .await
        .unwrap();
    assert_eq!(wieder, vec![geaendert]);
    assert_eq!(b.kartenstaende(konto, &[k1, k2]).await.unwrap().len(), 2);
}

/// Eine Antwort schreibt Stand, Ergebnis, Tagessumme und Gesamtzahlen in einem Zug.
async fn antwort_buchen<B: Bestaende + Vorbereiten>(b: &B) {
    let konto = b.neu_konto("vertrag-antwort").await.unwrap();
    let block = b.neu_block("Vertrag-Antwort", None).await.unwrap();
    let karte = b.neu_karte(block, "frage").await.unwrap();
    let stand = Kartenstand::neu(konto, karte, tag(24)).nach_antwort(true, tag(24));
    for (richtig, stunde) in [(true, 9), (false, 10)] {
        b.antwort_buchen(&Antwortbuchung {
            benutzer: konto,
            lernblock: block,
            stand: stand.clone(),
            ergebnis: Lernergebnis {
                karte,
                modus: "zauber".into(),
                richtig,
                zeitstempel: zeit(24, stunde),
            },
            heute: tag(24),
            serie: richtig.then_some((3, tag(24))),
        })
        .await
        .unwrap();
    }
    assert_eq!(b.kartenstaende(konto, &[karte]).await.unwrap(), vec![stand]);
    let e = b.lernergebnisse(konto, &[karte]).await.unwrap();
    assert_eq!(
        e.iter().map(|e| e.richtig).collect::<Vec<_>>(),
        vec![true, false]
    );
    assert_eq!(e[0].modus, "zauber");
    let t = b.tagesstatistiken(konto, block, tag(24)).await.unwrap();
    assert_eq!(
        t,
        vec![Tagesstatistik {
            lernblock: block,
            datum: tag(24),
            gelernt: 2,
            richtig: 1,
            falsch: 1
        }]
    );
    assert!(
        b.tagesstatistiken(konto, block, tag(25))
            .await
            .unwrap()
            .is_empty()
    );
    let s = b.benutzerstatistik(konto).await.unwrap();
    assert_eq!((s.gesamt_gelernt, s.gesamt_richtig, s.streak), (2, 1, 3));
    assert_eq!(s.letzter_lerntag, Some(tag(24)));
}

/// Antworten im Zeitraum, auf Wunsch nur zu Blöcken; nur die des Kontos.
async fn lernergebnisse_zwischen<B: Bestaende + Vorbereiten>(b: &B) {
    let konto = b.neu_konto("vertrag-zeitraum").await.unwrap();
    let fremd = b.neu_konto("vertrag-zeitraum-fremd").await.unwrap();
    let block = b.neu_block("Vertrag-Zeitraum", None).await.unwrap();
    let anderer = b.neu_block("Vertrag-Zeitraum-2", None).await.unwrap();
    let k1 = b.neu_karte(block, "a").await.unwrap();
    let k2 = b.neu_karte(anderer, "b").await.unwrap();
    for (wer, karte, lb, stunde) in [
        (konto, k1, block, 8),
        (konto, k2, anderer, 9),
        (konto, k1, block, 23),
        (fremd, k1, block, 9),
    ] {
        b.antwort_buchen(&Antwortbuchung {
            benutzer: wer,
            lernblock: lb,
            stand: Kartenstand::neu(wer, karte, tag(24)),
            ergebnis: Lernergebnis {
                karte,
                modus: "klassisch".into(),
                richtig: true,
                zeitstempel: zeit(24, stunde),
            },
            heute: tag(24),
            serie: None,
        })
        .await
        .unwrap();
    }
    let alle = b
        .lernergebnisse_zwischen(konto, zeit(24, 0), zeit(24, 23), None)
        .await
        .unwrap();
    assert_eq!(alle.len(), 2, "bis ist ausgeschlossen, fremde zählen nicht");
    let nur = b
        .lernergebnisse_zwischen(konto, zeit(24, 0), zeit(25, 0), Some(&[anderer]))
        .await
        .unwrap();
    assert_eq!(nur.iter().map(|e| e.karte).collect::<Vec<_>>(), vec![k2]);
    let keine = b
        .lernergebnisse_zwischen(konto, zeit(24, 0), zeit(25, 0), Some(&[]))
        .await
        .unwrap();
    assert!(keine.is_empty());
}

/// Statistik: fehlt sie, gilt die Vorgabe „klassisch“; Modus und Profil lassen sich setzen.
async fn statistik_und_profil<B: Bestaende + Vorbereiten>(b: &B) {
    let konto = b.neu_konto("vertrag-profil").await.unwrap();
    let stufe = b.neu_stufe(92).await.unwrap();
    let s = b.benutzerstatistik(konto).await.unwrap();
    assert_eq!(s.bevorzugter_modus, "klassisch");
    assert_eq!((s.streak, s.gesamt_gelernt), (0, 0));

    b.bevorzugten_modus_setzen(konto, Lernmodus::MultipleChoice)
        .await
        .unwrap();
    assert_eq!(
        b.benutzerstatistik(konto).await.unwrap().modus(),
        Lernmodus::MultipleChoice
    );

    b.profil_speichern(konto, "Lena", "Lernbär", Some(stufe))
        .await
        .unwrap();
    let k = b.benutzer(konto).await.unwrap().unwrap();
    assert_eq!(
        (k.vorname.as_str(), k.nachname.as_str()),
        ("Lena", "Lernbär")
    );
    assert_eq!(
        b.benutzerstatistik(konto)
            .await
            .unwrap()
            .bevorzugte_jahrgangsstufe,
        Some(stufe)
    );
    b.profil_speichern(konto, "Lena", "Lernbär", None)
        .await
        .unwrap();
    assert_eq!(
        b.benutzerstatistik(konto)
            .await
            .unwrap()
            .bevorzugte_jahrgangsstufe,
        None
    );
    assert!(
        b.benutzer(BenutzerId::from_trusted(987_654))
            .await
            .unwrap()
            .is_none()
    );
}

/// Blockwahl: Reihenfolge der Wahl, doppelte und unbekannte Blöcke übergangen, je Konto.
async fn blockwahl<B: Bestaende + Vorbereiten>(b: &B) {
    let konto = b.neu_konto("vertrag-wahl").await.unwrap();
    let anderes = b.neu_konto("vertrag-wahl-2").await.unwrap();
    let x = b.neu_block("Vertrag-Wahl-X", None).await.unwrap();
    let y = b.neu_block("Vertrag-Wahl-Y", None).await.unwrap();
    b.blockwahl_aendern(konto, &[y, x, LernblockId::from_trusted(987_654)], &[])
        .await
        .unwrap();
    b.blockwahl_aendern(konto, &[y], &[]).await.unwrap();
    assert_eq!(b.gewaehlte_bloecke(konto).await.unwrap(), vec![y, x]);
    b.blockwahl_aendern(konto, &[], &[y]).await.unwrap();
    assert_eq!(b.gewaehlte_bloecke(konto).await.unwrap(), vec![x]);
    assert!(b.gewaehlte_bloecke(anderes).await.unwrap().is_empty());
}

/// Tests: je Konto eindeutige Namen, fremde unsichtbar, Karten einmal drin.
async fn uebungssets<B: Bestaende + Vorbereiten>(b: &B) {
    let konto = b.neu_konto("vertrag-tests").await.unwrap();
    let fremd = b.neu_konto("vertrag-tests-fremd").await.unwrap();
    let block = b.neu_block("Vertrag-Tests", None).await.unwrap();
    let k1 = b.neu_karte(block, "eins").await.unwrap();
    let k2 = b.neu_karte(block, "zwei").await.unwrap();

    let Benennung::Gespeichert(t) = b.test_anlegen(konto, "Vertrag B", "x").await.unwrap() else {
        panic!("nicht angelegt");
    };
    assert_eq!(
        b.test_anlegen(konto, "Vertrag B", "").await.unwrap(),
        Benennung::NameVergeben
    );
    assert!(matches!(
        b.test_anlegen(fremd, "Vertrag B", "").await.unwrap(),
        Benennung::Gespeichert(_)
    ));
    let a = b.test_mit_namen(konto, "Vertrag A").await.unwrap();
    assert_eq!(b.test_mit_namen(konto, "Vertrag A").await.unwrap(), a);
    let namen: Vec<String> = b
        .tests(konto)
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(namen, vec!["Vertrag A", "Vertrag B"]);

    assert!(b.test(fremd, t).await.unwrap().is_none());
    assert_eq!(
        b.test_aendern(konto, t, "Vertrag A", "").await.unwrap(),
        Benennung::NameVergeben
    );
    assert_eq!(
        b.test_aendern(konto, t, "Vertrag C", "neu").await.unwrap(),
        Benennung::Gespeichert(t)
    );
    let test = b.test(konto, t).await.unwrap().unwrap();
    assert_eq!(
        (test.name.as_str(), test.beschreibung.as_str()),
        ("Vertrag C", "neu")
    );

    assert_eq!(b.karten_aufnehmen(konto, t, &[k1]).await.unwrap(), 1);
    assert_eq!(b.karten_aufnehmen(konto, t, &[k1, k2]).await.unwrap(), 1);
    b.karte_herausnehmen(konto, t, k1).await.unwrap();
    assert_eq!(b.test(konto, t).await.unwrap().unwrap().karten, vec![k2]);

    b.test_loeschen(fremd, t).await.unwrap();
    assert!(
        b.test(konto, t).await.unwrap().is_some(),
        "fremdes Löschen wirkt nicht"
    );
    b.test_loeschen(konto, t).await.unwrap();
    assert!(b.test(konto, t).await.unwrap().is_none());
    assert!(b.karte(k2).await.unwrap().is_some(), "die Karte bleibt");
    assert!(
        b.test(konto, TestId::from_trusted(987_654))
            .await
            .unwrap()
            .is_none()
    );
}

macro_rules! faelle {
    ($modul:ident, $neu:expr) => {
        mod $modul {
            use super::*;

            faelle!(@fall $neu, lernstoff_lesen, kartenstaende, antwort_buchen,
                lernergebnisse_zwischen, statistik_und_profil, blockwahl, uebungssets);
        }
    };
    (@fall $neu:expr, $($fall:ident),+) => {
        $(
            #[tokio::test]
            async fn $fall() {
                let b = $neu;
                super::$fall(&b).await;
            }
        )+
    };
}

faelle!(speicher, Speicher::neu());
