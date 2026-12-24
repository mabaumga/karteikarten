//! Vertragstests der Bestands-Ports: Jede Port-Methode steckt in mindestens einem Fall. Ein Fall
//! ist eine generische Funktion über `Bestaende + Vorbereiten`; das Makro `faelle!` macht daraus
//! je Adapter einen eigenen Test (`speicher::<fall>`, `sqlite::<fall>`). Ein Fall legt seine Daten
//! selbst an (eindeutige Namen) und prüft nur diese. Der SQLite-Adapter läuft je Fall auf einer
//! eigenen Wegwerf-Datei aus dem Schema-Abzug (kein Docker, deshalb auch in `make rust-dod`).
//!
//! Was kein Port anlegen kann (Lernstoff, Konten), legt `Vorbereiten` je Adapter an: im Speicher
//! über dessen Methoden, in SQLite per SQL in den Formaten der Django-Fassung (wie die Saat der
//! HTTP-Szenarien, `tests/bdd/http/testdaten.py`).

use std::future::Future;

use chrono::{NaiveDate, NaiveDateTime};
use karteikarten_db_memory::Speicher;
use karteikarten_db_sqlite::Sqlite;
use karteikarten_domain::id::{
    BenutzerId, EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId, TestId,
};
use karteikarten_domain::leitner::{Kartenstand, Stufe};
use karteikarten_domain::lernmodus::Lernmodus;
use karteikarten_domain::lernstoff::Lernblock;
use karteikarten_domain::ports::{
    Antwortbuchung, Benennung, Bestaende, Blockdaten, Buchdaten, Ergebnis, Fehler, Kapiteldaten,
    Kartendaten, Kontoaenderung, Kontoanlage, Kontodaten, Lernergebnis, Offlineblock, Offlinekarte,
    Tagesstatistik,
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
    fn neu_buch(
        &self,
        name: &str,
        schulfach: Option<SchulfachId>,
    ) -> impl Future<Output = Ergebnis<LehrwerkId>>;
    fn neu_kapitel(
        &self,
        buch: LehrwerkId,
        name: &str,
    ) -> impl Future<Output = Ergebnis<EinheitId>>;
    fn neu_block_im_kapitel(
        &self,
        name: &str,
        kapitel: EinheitId,
        schulfach: Option<SchulfachId>,
    ) -> impl Future<Output = Ergebnis<LernblockId>>;
    /// Konto mit Kennwort-Hash, `is_active` und Pflicht zum Kennwortwechsel.
    fn neu_zugang(
        &self,
        name: &str,
        hash: &str,
        aktiv: bool,
        pflicht: bool,
    ) -> impl Future<Output = Ergebnis<BenutzerId>>;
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
            beschreibung: String::new(),
            lehrbuch: String::new(),
        })
    }
    async fn neu_karte(&self, block: LernblockId, begriff: &str) -> Ergebnis<KarteId> {
        self.karte_anlegen(block, begriff, &format!("{begriff}-def"))
    }
    async fn neu_konto(&self, name: &str) -> Ergebnis<BenutzerId> {
        self.benutzer_anlegen(name, false)
    }
    async fn neu_buch(&self, name: &str, schulfach: Option<SchulfachId>) -> Ergebnis<LehrwerkId> {
        self.lehrwerk_anlegen(name, "", schulfach)
    }
    async fn neu_kapitel(&self, buch: LehrwerkId, name: &str) -> Ergebnis<EinheitId> {
        self.einheit_anlegen(buch, name, 1)
    }
    async fn neu_block_im_kapitel(
        &self,
        name: &str,
        kapitel: EinheitId,
        schulfach: Option<SchulfachId>,
    ) -> Ergebnis<LernblockId> {
        self.lernblock_anlegen(Lernblock {
            id: LernblockId::from_trusted(0),
            name: name.into(),
            schulfach,
            jahrgangsstufe: None,
            einheit: Some(kapitel),
            bidirektional: false,
            vorderseite: None,
            rueckseite: None,
            beschreibung: String::new(),
            lehrbuch: String::new(),
        })
    }
    async fn neu_zugang(
        &self,
        name: &str,
        hash: &str,
        aktiv: bool,
        pflicht: bool,
    ) -> Ergebnis<BenutzerId> {
        let id = self.benutzer_anlegen(name, false)?;
        self.zugang_setzen(id, hash, aktiv)?;
        self.pflicht_setzen(id, pflicht)?;
        Ok(id)
    }
}

/// Wegwerf-Datei je Fall, im Build-Verzeichnis des Tests (nicht in `/tmp`).
async fn wegwerf() -> Sqlite {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NUMMER: AtomicUsize = AtomicUsize::new(0);
    let verzeichnis = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"));
    let pfad = verzeichnis.join(format!(
        "vertrag-{}-{}.sqlite3",
        std::process::id(),
        NUMMER.fetch_add(1, Ordering::Relaxed)
    ));
    match Sqlite::neu_aus_schema(&pfad).await {
        Ok(s) => s,
        Err(e) => panic!("Wegwerf-Datenbank: {e}"),
    }
}

fn sql(e: sqlx::Error) -> Fehler {
    Fehler(format!("Vorbereiten: {e}"))
}

const JETZT: &str = "2026-12-24 08:00:00.123456";

impl Vorbereiten for Sqlite {
    async fn neu_schulfach(&self, name: &str) -> Ergebnis<SchulfachId> {
        let r =
            sqlx::query("INSERT INTO karteikarten_schulfach (name, beschreibung) VALUES (?, '')")
                .bind(name)
                .execute(self.pool())
                .await
                .map_err(sql)?;
        Ok(SchulfachId::from_trusted(r.last_insert_rowid()))
    }
    async fn neu_stufe(&self, stufe: i64) -> Ergebnis<JahrgangsstufeId> {
        let r = sqlx::query(
            "INSERT INTO karteikarten_jahrgangsstufe (stufe, bezeichnung) VALUES (?, '')",
        )
        .bind(stufe)
        .execute(self.pool())
        .await
        .map_err(sql)?;
        Ok(JahrgangsstufeId::from_trusted(r.last_insert_rowid()))
    }
    async fn neu_block(&self, name: &str, schulfach: Option<SchulfachId>) -> Ergebnis<LernblockId> {
        block_einfuegen(self, name, None, schulfach).await
    }
    async fn neu_karte(&self, block: LernblockId, begriff: &str) -> Ergebnis<KarteId> {
        let r = sqlx::query(
            "INSERT INTO karteikarten_karteikarte (lernblock_id, begriff, definition, beispiele,
                beispiel_json, zusatz_label, zusatz_wert, zusatz_json, tags, seite, fach,
                naechste_wiederholung, erstellt_am, aktualisiert_am)
             VALUES (?, ?, ?, '', '{}', '', '', '{}', '[]', '', 1, '2026-12-24', ?, ?)",
        )
        .bind(block.get())
        .bind(begriff)
        .bind(format!("{begriff}-def"))
        .bind(JETZT)
        .bind(JETZT)
        .execute(self.pool())
        .await
        .map_err(sql)?;
        Ok(KarteId::from_trusted(r.last_insert_rowid()))
    }
    async fn neu_konto(&self, name: &str) -> Ergebnis<BenutzerId> {
        self.neu_zugang(name, "", true, false).await
    }
    async fn neu_buch(&self, name: &str, schulfach: Option<SchulfachId>) -> Ergebnis<LehrwerkId> {
        let r = sqlx::query(
            "INSERT INTO karteikarten_lehrwerk (name, band, verlag, sprachen, erstellt_am,
                jahrgangsstufe_id, schulfach_id) VALUES (?, '', '', '[]', ?, NULL, ?)",
        )
        .bind(name)
        .bind(JETZT)
        .bind(schulfach.map(SchulfachId::get))
        .execute(self.pool())
        .await
        .map_err(sql)?;
        Ok(LehrwerkId::from_trusted(r.last_insert_rowid()))
    }
    async fn neu_kapitel(&self, buch: LehrwerkId, name: &str) -> Ergebnis<EinheitId> {
        let r = sqlx::query(
            "INSERT INTO karteikarten_lehrwerkunit (name, beschreibung, reihenfolge, lehrwerk_id)
             VALUES (?, '', 1, ?)",
        )
        .bind(name)
        .bind(buch.get())
        .execute(self.pool())
        .await
        .map_err(sql)?;
        Ok(EinheitId::from_trusted(r.last_insert_rowid()))
    }
    async fn neu_block_im_kapitel(
        &self,
        name: &str,
        kapitel: EinheitId,
        schulfach: Option<SchulfachId>,
    ) -> Ergebnis<LernblockId> {
        block_einfuegen(self, name, Some(kapitel), schulfach).await
    }
    async fn neu_zugang(
        &self,
        name: &str,
        hash: &str,
        aktiv: bool,
        pflicht: bool,
    ) -> Ergebnis<BenutzerId> {
        let r = sqlx::query(
            "INSERT INTO auth_user (password, is_superuser, username, first_name, last_name,
                email, is_staff, is_active, date_joined) VALUES (?, 0, ?, '', '', '', 0, ?, ?)",
        )
        .bind(hash)
        .bind(name)
        .bind(aktiv)
        .bind(JETZT)
        .execute(self.pool())
        .await
        .map_err(sql)?;
        let id = r.last_insert_rowid();
        sqlx::query(
            "INSERT INTO karteikarten_benutzerstatistik (benutzer_id, muss_passwort_aendern,
                letzter_lerntag, streak, gesamt_gelernt, gesamt_richtig, bevorzugter_modus,
                bevorzugte_jahrgangsstufe_id) VALUES (?, ?, NULL, 0, 0, 0, 'klassisch', NULL)",
        )
        .bind(id)
        .bind(pflicht)
        .execute(self.pool())
        .await
        .map_err(sql)?;
        Ok(BenutzerId::from_trusted(id))
    }
}

async fn block_einfuegen(
    s: &Sqlite,
    name: &str,
    kapitel: Option<EinheitId>,
    schulfach: Option<SchulfachId>,
) -> Ergebnis<LernblockId> {
    let r = sqlx::query(
        "INSERT INTO karteikarten_lernblock (name, beschreibung, bidirektional, thema, lehrbuch,
            feld_konfiguration, import_quelle, import_hash, erstellt_am, aktualisiert_am,
            jahrgangsstufe_id, schulfach_id, lehrwerk_unit_id)
         VALUES (?, '', 0, '', '', '{}', '', '', ?, ?, NULL, ?, ?)",
    )
    .bind(name)
    .bind(JETZT)
    .bind(JETZT)
    .bind(schulfach.map(SchulfachId::get))
    .bind(kapitel.map(EinheitId::get))
    .execute(s.pool())
    .await
    .map_err(sql)?;
    Ok(LernblockId::from_trusted(r.last_insert_rowid()))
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

/// Lehrwerk und Einheit lesen; das Schulfach des Lehrwerks geht dem des Blocks vor.
async fn lehrwerk_und_einheit<B: Bestaende + Vorbereiten>(b: &B) {
    let englisch = b.neu_schulfach("Vertrag-Englisch").await.unwrap();
    let anderes = b.neu_schulfach("Vertrag-Anderes").await.unwrap();
    let buch = b.neu_buch("Vertrag-Buch", Some(englisch)).await.unwrap();
    let kapitel = b.neu_kapitel(buch, "Vertrag-Kapitel").await.unwrap();
    let block = b
        .neu_block_im_kapitel("Vertrag-Im-Kapitel", kapitel, Some(anderes))
        .await
        .unwrap();

    let lw = b.lehrwerk(buch).await.unwrap().unwrap();
    assert_eq!(
        (lw.name.as_str(), lw.schulfach),
        ("Vertrag-Buch", Some(englisch))
    );
    let e = b.einheit(kapitel).await.unwrap().unwrap();
    assert_eq!((e.lehrwerk, e.name.as_str()), (buch, "Vertrag-Kapitel"));
    assert!(
        b.lehrwerk(LehrwerkId::from_trusted(987_654))
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        b.einheit(EinheitId::from_trusted(987_654))
            .await
            .unwrap()
            .is_none()
    );

    let eb = b.lernblock(block).await.unwrap().unwrap();
    assert_eq!(eb.block.einheit, Some(kapitel));
    assert_eq!(eb.einordnung.lehrwerk.map(|l| l.id), Some(buch));
    assert_eq!(eb.einordnung.einheit.map(|e| e.id), Some(kapitel));
    assert_eq!(eb.einordnung.schulfach.map(|f| f.id), Some(englisch));
}

/// Texte sortieren byteweise wie SQLite ohne Collation: Großbuchstaben vor kleinen, Umlaute hinten.
async fn sortierung_byteweise<B: Bestaende + Vorbereiten>(b: &B) {
    let namen = ["Vertrag-Ä", "Vertrag-b", "Vertrag-Z", "Vertrag-a"];
    for n in namen {
        b.neu_block(n, None).await.unwrap();
    }
    let reihe: Vec<String> = b
        .lernbloecke()
        .await
        .unwrap()
        .into_iter()
        .map(|e| e.block.name)
        .filter(|n| namen.contains(&n.as_str()))
        .collect();
    assert_eq!(
        reihe,
        vec!["Vertrag-Z", "Vertrag-a", "Vertrag-b", "Vertrag-Ä"]
    );
}

/// Anmeldung und Sitzungen: aktive Konten, Ablauf, Pflicht zum Wechsel, Kennwortwechsel beendet
/// die anderen Sitzungen.
async fn zugang<B: Bestaende + Vorbereiten>(b: &B) {
    let lena = b
        .neu_zugang("vertrag-lena", "pbkdf2_sha256$1$salz$alt", true, true)
        .await
        .unwrap();
    let gesperrt = b
        .neu_zugang("vertrag-gesperrt", "pbkdf2_sha256$1$salz$x", false, false)
        .await
        .unwrap();
    assert!(b.anmeldekonto("vertrag-niemand").await.unwrap().is_none());
    assert!(
        b.anmeldekonto("VERTRAG-LENA").await.unwrap().is_none(),
        "genau wie Django"
    );
    let k = b.anmeldekonto("vertrag-lena").await.unwrap().unwrap();
    assert_eq!(
        (k.id, k.kennwort_hash.as_str(), k.aktiv),
        (lena, "pbkdf2_sha256$1$salz$alt", true)
    );
    assert!(
        !b.anmeldekonto("vertrag-gesperrt")
            .await
            .unwrap()
            .unwrap()
            .aktiv
    );

    let (jetzt, ablauf) = (zeit(24, 8), zeit(24, 9));
    b.sitzung_eroeffnen(lena, "hash-a", ablauf, jetzt)
        .await
        .unwrap();
    b.sitzung_eroeffnen(lena, "hash-b", ablauf, jetzt)
        .await
        .unwrap();
    b.sitzung_eroeffnen(gesperrt, "hash-g", ablauf, jetzt)
        .await
        .unwrap();
    let s = b.sitzungskonto("hash-a", jetzt).await.unwrap().unwrap();
    assert_eq!((s.benutzer.id, s.muss_passwort_aendern), (lena, true));
    assert_eq!(s.daten, "{}", "neue Sitzung ohne Werte");
    b.sitzungsdaten_setzen("hash-a", r#"{"x":[1,2]}"#)
        .await
        .unwrap();
    b.sitzungsdaten_setzen("hash-x", "{}").await.unwrap();
    let s = b.sitzungskonto("hash-a", jetzt).await.unwrap().unwrap();
    assert_eq!(s.daten, r#"{"x":[1,2]}"#);
    let s = b.sitzungskonto("hash-b", jetzt).await.unwrap().unwrap();
    assert_eq!(s.daten, "{}", "Werte je Sitzung");
    assert!(
        b.sitzungskonto("hash-a", ablauf).await.unwrap().is_none(),
        "abgelaufen"
    );
    assert!(b.sitzungskonto("hash-x", jetzt).await.unwrap().is_none());
    assert!(
        b.sitzungskonto("hash-g", jetzt).await.unwrap().is_none(),
        "gesperrt"
    );

    b.kennwort_setzen(lena, "pbkdf2_sha256$1$salz$neu", "hash-a")
        .await
        .unwrap();
    assert_eq!(
        b.kennwort_hash(lena).await.unwrap().as_deref(),
        Some("pbkdf2_sha256$1$salz$neu")
    );
    let s = b.sitzungskonto("hash-a", jetzt).await.unwrap().unwrap();
    assert!(!s.muss_passwort_aendern);
    assert!(
        b.sitzungskonto("hash-b", jetzt).await.unwrap().is_none(),
        "andere enden"
    );
    b.sitzung_beenden("hash-a").await.unwrap();
    b.sitzung_beenden("hash-a").await.unwrap();
    assert!(b.sitzungskonto("hash-a", jetzt).await.unwrap().is_none());
    assert!(
        b.kennwort_hash(BenutzerId::from_trusted(987_654))
            .await
            .unwrap()
            .is_none()
    );
}

/// Die Felder der Offline-Nutzung, die sonst kein Fall setzt (Welle 4, KK-35).
trait VorbereitenOffline {
    fn blocktexte(
        &self,
        block: LernblockId,
        beschreibung: &str,
        thema: &str,
    ) -> impl Future<Output = Ergebnis<()>>;
    /// Setzt alle Felder außer Nummer, Block, Begriff und Definition.
    fn offline_felder(&self, felder: &Offlinekarte) -> impl Future<Output = Ergebnis<()>>;
}

impl VorbereitenOffline for Speicher {
    async fn blocktexte(
        &self,
        block: LernblockId,
        beschreibung: &str,
        thema: &str,
    ) -> Ergebnis<()> {
        self.blocktexte_setzen(block, beschreibung, thema)
    }
    async fn offline_felder(&self, felder: &Offlinekarte) -> Ergebnis<()> {
        self.offline_felder_setzen(felder.id, felder.clone())
    }
}

impl VorbereitenOffline for Sqlite {
    async fn blocktexte(
        &self,
        block: LernblockId,
        beschreibung: &str,
        thema: &str,
    ) -> Ergebnis<()> {
        sqlx::query("UPDATE karteikarten_lernblock SET beschreibung = ?, thema = ? WHERE id = ?")
            .bind(beschreibung)
            .bind(thema)
            .bind(block.get())
            .execute(self.pool())
            .await
            .map_err(sql)?;
        Ok(())
    }
    async fn offline_felder(&self, f: &Offlinekarte) -> Ergebnis<()> {
        sqlx::query(
            "UPDATE karteikarten_karteikarte SET beispiele = ?, beispiel_json = ?,
                zusatz_label = ?, zusatz_wert = ?, zusatz_json = ?, tags = ?, seite = ?
             WHERE id = ?",
        )
        .bind(&f.beispiele)
        .bind(&f.beispiel_json)
        .bind(&f.zusatz_label)
        .bind(&f.zusatz_wert)
        .bind(&f.zusatz_json)
        .bind(&f.tags)
        .bind(&f.seite)
        .bind(f.id.get())
        .execute(self.pool())
        .await
        .map_err(sql)?;
        Ok(())
    }
}

/// Offline-Abgleich: nur vorhandene Blöcke nach Name, Karten der Blöcke nach Begriff mit allen
/// Feldern, die JSON-Felder als gespeicherter Text.
async fn offline_abgleich<B: Bestaende + Vorbereiten + VorbereitenOffline>(b: &B) {
    let zweiter = b.neu_block("Vertrag-Offline-B", None).await.unwrap();
    let erster = b.neu_block("Vertrag-Offline-A", None).await.unwrap();
    let fremd = b.neu_block("Vertrag-Offline-C", None).await.unwrap();
    b.blocktexte(zweiter, "Beschreibung", "Thema")
        .await
        .unwrap();
    let zebra = b.neu_karte(zweiter, "zebra").await.unwrap();
    let affe = b.neu_karte(zweiter, "affe").await.unwrap();
    b.neu_karte(fremd, "fremd").await.unwrap();
    let voll = Offlinekarte {
        id: zebra,
        lernblock: zweiter,
        begriff: "zebra".into(),
        definition: "zebra-def".into(),
        beispiele: "Ein Zebra.".into(),
        beispiel_json: r#"{"fr": "un z\u00e8bre"}"#.into(),
        zusatz_label: "Herkunft".into(),
        zusatz_wert: "Afrika".into(),
        zusatz_json: r#"{"lautschrift": "[ze:bra]"}"#.into(),
        tags: r#"["tier", "afrika"]"#.into(),
        seite: "12".into(),
    };
    b.offline_felder(&voll).await.unwrap();

    let bloecke = b
        .offline_bloecke(&[zweiter, LernblockId::from_trusted(987_654), erster])
        .await
        .unwrap();
    assert_eq!(
        bloecke,
        vec![
            Offlineblock {
                id: erster,
                name: "Vertrag-Offline-A".into(),
                beschreibung: String::new(),
                thema: String::new(),
                bidirektional: false,
            },
            Offlineblock {
                id: zweiter,
                name: "Vertrag-Offline-B".into(),
                beschreibung: "Beschreibung".into(),
                thema: "Thema".into(),
                bidirektional: false,
            },
        ]
    );
    let karten = b.offline_karten(&[zweiter]).await.unwrap();
    assert_eq!(
        karten,
        vec![
            Offlinekarte {
                id: affe,
                lernblock: zweiter,
                begriff: "affe".into(),
                definition: "affe-def".into(),
                beispiele: String::new(),
                beispiel_json: "{}".into(),
                zusatz_label: String::new(),
                zusatz_wert: String::new(),
                zusatz_json: "{}".into(),
                tags: "[]".into(),
                seite: String::new(),
            },
            voll,
        ]
    );
    assert!(b.offline_karten(&[]).await.unwrap().is_empty());
    assert!(b.offline_bloecke(&[]).await.unwrap().is_empty());
}

/// Benutzerverwaltung (Welle 5, 5e): anlegen mit Pflicht zum Kennwortwechsel, Namen vergeben,
/// ändern (ein neues Kennwort beendet die Sitzungen), Liste nach Name, Löschen samt Abhängigen.
async fn kontenpflege<B: Bestaende + Vorbereiten>(b: &B) {
    let jetzt = zeit(24, 8);
    let tom = Kontodaten {
        benutzername: "vertrag-kp-tom".into(),
        vorname: "Tom".into(),
        nachname: "Test".into(),
        email: "tom@example.org".into(),
        mitarbeiter: false,
        kennwort_hash: "pbkdf2_sha256$1$salz$eins".into(),
    };
    assert!(!b.benutzername_vergeben("vertrag-kp-tom").await.unwrap());
    let Kontoanlage::Angelegt(id) = b.konto_anlegen(&tom, jetzt).await.unwrap() else {
        panic!("das Konto muss neu sein");
    };
    assert!(b.benutzername_vergeben("vertrag-kp-tom").await.unwrap());
    assert!(!b.benutzername_vergeben("VERTRAG-KP-TOM").await.unwrap());
    assert_eq!(
        b.konto_anlegen(&tom, jetzt).await.unwrap(),
        Kontoanlage::NameVergeben
    );
    let anfang = b.neu_konto("vertrag-kp-anna").await.unwrap();

    let k = b.konto_mit_statistik(id).await.unwrap().unwrap();
    assert_eq!(
        (
            k.benutzer.benutzername.as_str(),
            k.benutzer.vorname.as_str(),
            k.email.as_str(),
            k.benutzer.ist_mitarbeiter,
            k.aktiv,
            k.muss_passwort_aendern,
            k.bloecke,
            (k.streak, k.gesamt_gelernt, k.gesamt_richtig)
        ),
        (
            "vertrag-kp-tom",
            "Tom",
            "tom@example.org",
            false,
            true,
            true,
            0,
            (0, 0, 0)
        )
    );
    let z = b.anmeldekonto("vertrag-kp-tom").await.unwrap().unwrap();
    assert_eq!(
        (z.id, z.kennwort_hash.as_str()),
        (id, "pbkdf2_sha256$1$salz$eins")
    );
    let namen: Vec<_> = b
        .konten()
        .await
        .unwrap()
        .into_iter()
        .filter(|k| k.benutzer.benutzername.starts_with("vertrag-kp-"))
        .map(|k| k.benutzer.id)
        .collect();
    assert_eq!(namen, vec![anfang, id], "nach Benutzername");
    assert!(
        b.konto_mit_statistik(BenutzerId::from_trusted(i64::MAX))
            .await
            .unwrap()
            .is_none()
    );

    // Ändern ohne Kennwort: Sitzung und Pflicht bleiben, Kennwort bleibt.
    let ablauf = zeit(24, 12);
    b.sitzung_eroeffnen(id, "kp-hash-a", ablauf, jetzt)
        .await
        .unwrap();
    b.sitzung_eroeffnen(id, "kp-hash-b", ablauf, jetzt)
        .await
        .unwrap();
    let aenderung = Kontoaenderung {
        vorname: "Thomas".into(),
        nachname: "Test".into(),
        email: String::new(),
        mitarbeiter: true,
        aktiv: true,
        kennwort_hash: None,
    };
    assert!(b.konto_aendern(id, &aenderung).await.unwrap());
    let k = b.konto_mit_statistik(id).await.unwrap().unwrap();
    assert_eq!(
        (
            k.benutzer.vorname.as_str(),
            k.email.as_str(),
            k.benutzer.ist_mitarbeiter
        ),
        ("Thomas", "", true)
    );
    assert!(b.sitzungskonto("kp-hash-a", jetzt).await.unwrap().is_some());
    assert_eq!(
        b.kennwort_hash(id).await.unwrap().as_deref(),
        Some("pbkdf2_sha256$1$salz$eins")
    );

    // Das Kennwort ist gesetzt, die Pflicht gilt (auch nach einem Wechsel), alle Sitzungen enden.
    b.kennwort_setzen(id, "pbkdf2_sha256$1$salz$zwei", "kp-hash-a")
        .await
        .unwrap();
    assert!(
        !b.konto_mit_statistik(id)
            .await
            .unwrap()
            .unwrap()
            .muss_passwort_aendern
    );
    b.sitzung_eroeffnen(id, "kp-hash-c", ablauf, jetzt)
        .await
        .unwrap();
    let mit_kennwort = Kontoaenderung {
        aktiv: false,
        kennwort_hash: Some("pbkdf2_sha256$1$salz$drei".into()),
        ..aenderung.clone()
    };
    assert!(b.konto_aendern(id, &mit_kennwort).await.unwrap());
    let k = b.konto_mit_statistik(id).await.unwrap().unwrap();
    assert_eq!((k.aktiv, k.muss_passwort_aendern), (false, true));
    assert_eq!(
        b.kennwort_hash(id).await.unwrap().as_deref(),
        Some("pbkdf2_sha256$1$salz$drei")
    );
    for hash in ["kp-hash-a", "kp-hash-b", "kp-hash-c"] {
        assert!(
            b.sitzungskonto(hash, jetzt).await.unwrap().is_none(),
            "{hash}"
        );
    }
    assert!(
        !b.konto_aendern(BenutzerId::from_trusted(i64::MAX), &aenderung)
            .await
            .unwrap()
    );

    // Löschen nimmt Tests, Stände, Blockwahl und Sitzungen mit; Lernstoff bleibt.
    let fach = b.neu_schulfach("Vertrag-KP-Fach").await.unwrap();
    let block = b.neu_block("Vertrag-KP-Block", Some(fach)).await.unwrap();
    let karte = b.neu_karte(block, "kp-karte").await.unwrap();
    b.kartenstaende_sichern(id, &[karte], tag(24))
        .await
        .unwrap();
    b.blockwahl_aendern(id, &[block], &[]).await.unwrap();
    let t = b.test_mit_namen(id, "kp-test").await.unwrap();
    b.karten_aufnehmen(id, t, &[karte]).await.unwrap();
    b.sitzung_eroeffnen(id, "kp-hash-d", zeit(25, 12), jetzt)
        .await
        .unwrap();
    assert_eq!(b.konto_mit_statistik(id).await.unwrap().unwrap().bloecke, 1);
    assert!(b.konto_loeschen(id).await.unwrap());
    assert!(!b.konto_loeschen(id).await.unwrap(), "nur einmal");
    assert!(b.konto_mit_statistik(id).await.unwrap().is_none());
    assert!(!b.benutzername_vergeben("vertrag-kp-tom").await.unwrap());
    assert!(b.tests(id).await.unwrap().is_empty());
    assert!(b.kartenstaende(id, &[karte]).await.unwrap().is_empty());
    assert!(b.gewaehlte_bloecke(id).await.unwrap().is_empty());
    assert!(b.sitzungskonto("kp-hash-d", jetzt).await.unwrap().is_none());
    assert!(
        b.karte(karte).await.unwrap().is_some(),
        "der Lernstoff bleibt"
    );
    assert!(b.konto_mit_statistik(anfang).await.unwrap().is_some());
}

/// Sicherung (Welle 5, 5e): Bücher nach Name, Kapitel, Blöcke, Karten nach Begriff; Blöcke ohne
/// Kapitel gehören zu keinem Buch.
async fn sicherung<B: Bestaende + Vorbereiten>(b: &B) {
    let fach = b.neu_schulfach("Vertrag-Sicherung-Fach").await.unwrap();
    let buch_b = b.neu_buch("Vertrag-Sicherung-B", Some(fach)).await.unwrap();
    b.neu_buch("Vertrag-Sicherung-A", None).await.unwrap();
    let kapitel = b.neu_kapitel(buch_b, "Unit 1").await.unwrap();
    let block = b
        .neu_block_im_kapitel("Block 1", kapitel, None)
        .await
        .unwrap();
    b.neu_karte(block, "zebra").await.unwrap();
    b.neu_karte(block, "affe").await.unwrap();
    let lose = b.neu_block("Vertrag-Sicherung-Lose", None).await.unwrap();
    b.neu_karte(lose, "lose-karte").await.unwrap();

    let inhalt: Vec<_> = b
        .sicherungsinhalt()
        .await
        .unwrap()
        .into_iter()
        .filter(|x| x.name.starts_with("Vertrag-Sicherung-"))
        .collect();
    let namen: Vec<_> = inhalt.iter().map(|x| x.name.as_str()).collect();
    assert_eq!(namen, ["Vertrag-Sicherung-A", "Vertrag-Sicherung-B"]);
    assert_eq!((inhalt[0].kapitel.len(), inhalt[0].anzahl_karten()), (0, 0));
    assert_eq!(inhalt[0].schulfach, None);
    let buch = &inhalt[1];
    assert_eq!(buch.schulfach.as_deref(), Some("Vertrag-Sicherung-Fach"));
    assert_eq!(buch.sprachen, "[]");
    assert_eq!(buch.anzahl_karten(), 2);
    let k = &buch.kapitel[0];
    assert_eq!(k.name, "Unit 1");
    let bl = &k.bloecke[0];
    assert_eq!((bl.name.as_str(), bl.bidirektional), ("Block 1", false));
    let begriffe: Vec<_> = bl.karten.iter().map(|k| k.begriff.as_str()).collect();
    assert_eq!(begriffe, ["affe", "zebra"], "nach Begriff");
    assert_eq!(bl.karten[0].definition, "affe-def");
}

/// Verwaltung (Welle 5, 5d): Bücher und Kapitel in Djangos Reihenfolge, Block mit Zuordnung,
/// Karten mit allen Feldern, Löschen samt Abhängigen (E4).
async fn pflege<B: Bestaende + Vorbereiten>(b: &B) {
    let jetzt = zeit(24, 9);
    let konto = b.neu_konto("vertrag-pflege").await.unwrap();
    let fach = b.neu_schulfach("Vertrag-Pflege-Fach").await.unwrap();
    let z = b
        .buch_anlegen(
            &Buchdaten {
                name: "Vertrag-Buch-Z".into(),
                band: "1".into(),
                verlag: "Klett".into(),
                schulfach: Some(fach),
                jahrgangsstufe: None,
            },
            jetzt,
        )
        .await
        .unwrap();
    let a = b
        .buch_anlegen(
            &Buchdaten {
                name: "Vertrag-Buch-A".into(),
                ..Buchdaten::default()
            },
            jetzt,
        )
        .await
        .unwrap();
    let namen: Vec<_> = b
        .buecher()
        .await
        .unwrap()
        .into_iter()
        .filter(|x| x.lehrwerk.name.starts_with("Vertrag-Buch"))
        .map(|x| (x.lehrwerk.id, x.verlag))
        .collect();
    assert_eq!(namen, vec![(a, String::new()), (z, "Klett".to_string())]);
    b.buch_aendern(
        a,
        &Buchdaten {
            name: "Vertrag-Buch-A".into(),
            band: "2".into(),
            verlag: "Cornelsen".into(),
            schulfach: None,
            jahrgangsstufe: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(b.lehrwerk(a).await.unwrap().unwrap().band, "2");

    let k2 = b
        .kapitel_anlegen(
            z,
            &Kapiteldaten {
                name: "Unit 2".into(),
                beschreibung: "zwei".into(),
                reihenfolge: 2,
            },
        )
        .await
        .unwrap();
    let k1 = b
        .kapitel_anlegen(
            z,
            &Kapiteldaten {
                name: "Unit 1".into(),
                beschreibung: String::new(),
                reihenfolge: 1,
            },
        )
        .await
        .unwrap();
    let ids: Vec<_> = b
        .kapitel_des_buchs(z)
        .await
        .unwrap()
        .into_iter()
        .map(|k| k.einheit.id)
        .collect();
    assert_eq!(ids, vec![k1, k2]);
    assert_eq!(b.kapitel(k2).await.unwrap().unwrap().beschreibung, "zwei");
    b.kapitel_aendern(
        k2,
        &Kapiteldaten {
            name: "Unit Zwei".into(),
            beschreibung: String::new(),
            reihenfolge: 0,
        },
    )
    .await
    .unwrap();
    assert_eq!(
        b.kapitel_des_buchs(z).await.unwrap()[0].einheit.name,
        "Unit Zwei"
    );

    let block = b
        .block_anlegen(
            &Blockdaten {
                name: "Vertrag-Pflege-Block".into(),
                beschreibung: "Beschreibung".into(),
                lehrbuch: "Buch".into(),
                bidirektional: true,
                einheit: Some(k1),
            },
            konto,
            jetzt,
        )
        .await
        .unwrap();
    assert_eq!(b.gewaehlte_bloecke(konto).await.unwrap(), vec![block]);
    let e = b.lernblock(block).await.unwrap().unwrap();
    assert_eq!(
        (
            e.block.beschreibung.as_str(),
            e.block.lehrbuch.as_str(),
            e.block.bidirektional
        ),
        ("Beschreibung", "Buch", true)
    );
    assert_eq!(e.einordnung.lehrwerk.map(|l| l.id), Some(z));
    b.block_aendern(
        block,
        &Blockdaten {
            name: "Vertrag-Pflege-Block-2".into(),
            ..Blockdaten::default()
        },
        jetzt,
    )
    .await
    .unwrap();
    let e = b.lernblock(block).await.unwrap().unwrap();
    assert_eq!(
        (e.block.name.as_str(), e.block.einheit),
        ("Vertrag-Pflege-Block-2", None)
    );

    let voll = Kartendaten {
        begriff: "Hund".into(),
        definition: "dog".into(),
        beispiele: "Der Hund bellt".into(),
        zusatz_label: "Plural".into(),
        zusatz_wert: "Hunde".into(),
    };
    let hund = b.karte_anlegen(block, &voll, jetzt).await.unwrap();
    let katze = b
        .karte_anlegen(
            block,
            &Kartendaten {
                begriff: "Katze".into(),
                definition: "cat".into(),
                ..Kartendaten::default()
            },
            jetzt,
        )
        .await
        .unwrap();
    let k = b.karte(hund).await.unwrap().unwrap();
    assert_eq!(
        (
            k.beispiele.as_str(),
            k.zusatz_label.as_str(),
            k.zusatz_wert.as_str()
        ),
        ("Der Hund bellt", "Plural", "Hunde")
    );
    b.karte_aendern(
        hund,
        &Kartendaten {
            begriff: "Hündin".into(),
            definition: "dog".into(),
            ..Kartendaten::default()
        },
        jetzt,
    )
    .await
    .unwrap();
    let k = b.karte(hund).await.unwrap().unwrap();
    assert_eq!((k.begriff.as_str(), k.beispiele.as_str()), ("Hündin", ""));

    b.kartenstaende_sichern(konto, &[hund, katze], tag(24))
        .await
        .unwrap();
    let test = b
        .test_mit_namen(konto, "Vertrag-Pflege-Test")
        .await
        .unwrap();
    b.karten_aufnehmen(konto, test, &[hund, katze])
        .await
        .unwrap();
    b.karte_loeschen(katze).await.unwrap();
    assert!(b.karte(katze).await.unwrap().is_none());
    assert!(b.kartenstaende(konto, &[katze]).await.unwrap().is_empty());
    assert_eq!(
        b.test(konto, test).await.unwrap().unwrap().karten,
        vec![hund]
    );

    b.block_loeschen(block).await.unwrap();
    assert!(b.lernblock(block).await.unwrap().is_none());
    assert!(b.karte(hund).await.unwrap().is_none());
    assert!(b.gewaehlte_bloecke(konto).await.unwrap().is_empty());
    assert!(
        b.test(konto, test)
            .await
            .unwrap()
            .unwrap()
            .karten
            .is_empty()
    );

    let im_kapitel = b
        .neu_block_im_kapitel("Vertrag-Pflege-Im-Kapitel", k1, None)
        .await
        .unwrap();
    b.kapitel_loeschen(k1).await.unwrap();
    assert!(b.kapitel(k1).await.unwrap().is_none());
    assert_eq!(
        b.lernblock(im_kapitel)
            .await
            .unwrap()
            .unwrap()
            .block
            .einheit,
        None
    );
    b.buch_loeschen(z).await.unwrap();
    assert!(b.lehrwerk(z).await.unwrap().is_none());
    assert!(b.kapitel(k2).await.unwrap().is_none());
}

/// Der JSON-Upload (Port `Einspielen`, Paket 5f): Anlegen, Abgleich per Begriff mit Lernstand,
/// Entfernen nur mit `entfernen`, und ein scheiternder Plan ändert nichts (eine Transaktion).
async fn einspielen<B: Bestaende + Vorbereiten>(b: &B) {
    use karteikarten_domain::anwendung::einspielen::{Herkunft, vorschau, zaehlen};
    use karteikarten_domain::lerninhalt;

    let datei = |karten: &str| {
        lerninhalt::lesen(
            format!(
                r#"{{"meta": {{"fach": "Vertrag-Fach-Ä", "lehrwerk": "Vertrag-Einspielen", "band": 3,
                     "klasse": 7, "verlag": "Klett", "sprachen": ["Englisch", "Deutsch"]}},
                   "felder": {{"vorderseite": "Englisch", "rueckseite": "Deutsch"}},
                   "inhalt": [{{"name": "Vertrag-U1", "beschreibung": "erste",
                     "bloecke": [{{"name": "Vertrag-B1", "bidirektional": false, "karten": {karten}}}]}}]}}"#
            )
            .as_bytes(),
        )
        .unwrap()
    };
    let herkunft = Herkunft {
        dateiname: "vertrag.json".into(),
        hash: "abc123".into(),
    };
    let jetzt = zeit(24, 9);
    assert!(
        b.einspielbestand("Vertrag-Einspielen", "3")
            .await
            .unwrap()
            .is_none()
    );

    let v1 = datei(
        r#"[{"vorne": "go", "hinten": "gehen", "beispiel": {"en": "I go", "de": "ich gehe"},
            "zusatz": {"Simple Past": "went", "Partizip": "gone"}, "tags": "verb", "seite": 12},
           {"vorne": "tree", "hinten": "Baum"}]"#,
    );
    let plan = vorschau(b, &v1, &herkunft).await.unwrap().plan;
    let buch = b.einspielen(&plan, jetzt).await.unwrap();

    let bestand = b
        .einspielbestand("Vertrag-Einspielen", "3")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(bestand.id, buch);
    assert_eq!(bestand.verlag, "Klett");
    assert_eq!(bestand.sprachen, r#"["Englisch", "Deutsch"]"#);
    assert_eq!(bestand.kapitel.len(), 1);
    let block = &bestand.kapitel[0].bloecke[0];
    assert_eq!(block.name, "Vertrag-B1");
    let go = &block.karten[0].felder;
    assert_eq!(
        (
            go.begriff.as_str(),
            go.beispiele.as_str(),
            go.beispiel_json.as_str()
        ),
        (
            "go",
            "en: I go / de: ich gehe",
            r#"{"en": "I go", "de": "ich gehe"}"#
        )
    );
    assert_eq!(
        (
            go.zusatz_label.as_str(),
            go.zusatz_wert.as_str(),
            go.tags.as_str(),
            go.seite.as_str()
        ),
        ("Simple Past", "went", r#"["verb"]"#, "12")
    );
    assert_eq!(block.karten[1].felder.tags, "[]");
    let (block_id, go_id, tree_id) = (block.id, go.id, block.karten[1].felder.id);
    let eingeordnet = b.lernblock(block_id).await.unwrap().unwrap();
    assert!(!eingeordnet.block.bidirektional);
    assert_eq!(
        eingeordnet.einordnung.schulfach.map(|f| f.name),
        Some("Vertrag-Fach-Ä".to_string())
    );
    let sicherung = b
        .sicherungsinhalt()
        .await
        .unwrap()
        .into_iter()
        .find(|x| x.name == "Vertrag-Einspielen")
        .unwrap();
    assert_eq!(sicherung.jahrgangsstufe, Some(7));
    assert_eq!(sicherung.kapitel[0].beschreibung, "erste");
    assert_eq!(
        sicherung.kapitel[0].bloecke[0].feld_konfiguration,
        r#"{"vorderseite": "Englisch", "rueckseite": "Deutsch"}"#
    );

    // Lernstand an beiden Karten; die zweite Datei ändert „go“, lässt „tree“ weg, bringt „cat“.
    let konto = b.neu_konto("vertrag-einspielen").await.unwrap();
    let mut staende = b
        .kartenstaende_sichern(konto, &[go_id, tree_id], tag(24))
        .await
        .unwrap();
    for s in &mut staende {
        s.stufe = Stufe::parse(4).unwrap();
    }
    b.kartenstaende_speichern(&staende).await.unwrap();
    let v2 = datei(
        r#"[{"vorne": "go", "hinten": "gehen, fahren"}, {"vorne": "cat", "hinten": "Katze"}]"#,
    );
    let wieder = vorschau(b, &v1, &herkunft).await.unwrap().plan;
    assert_eq!(zaehlen(&wieder).karten_unveraendert, 2);
    let plan = vorschau(b, &v2, &herkunft).await.unwrap().plan;
    let z = zaehlen(&plan);
    assert_eq!(
        (
            z.karten_neu,
            z.karten_geaendert,
            z.karten_fehlend,
            z.lernstaende_fehlend
        ),
        (1, 1, 1, 1)
    );
    assert_eq!(plan.buch.id, Some(buch));
    b.einspielen(&plan, jetzt).await.unwrap();
    let go = b.karte(go_id).await.unwrap().unwrap();
    assert_eq!(
        (go.definition.as_str(), go.beispiele.as_str()),
        ("gehen, fahren", "")
    );
    assert!(b.karte(tree_id).await.unwrap().is_some());
    assert_eq!(
        b.kartenstaende(konto, &[go_id, tree_id])
            .await
            .unwrap()
            .len(),
        2
    );
    assert_eq!(
        b.karten_des_blocks(block_id)
            .await
            .unwrap()
            .iter()
            .map(|k| k.begriff.as_str())
            .collect::<Vec<_>>(),
        vec!["cat", "go", "tree"]
    );

    // Mit `entfernen`: „tree“ geht samt Lernstand, „go“ behält seinen.
    let mut plan = vorschau(b, &v2, &herkunft).await.unwrap().plan;
    plan.entfernen = true;
    b.einspielen(&plan, jetzt).await.unwrap();
    assert!(b.karte(tree_id).await.unwrap().is_none());
    assert!(b.kartenstaende(konto, &[tree_id]).await.unwrap().is_empty());
    let go_stand = b.kartenstaende(konto, &[go_id]).await.unwrap();
    assert_eq!(go_stand[0].stufe.get(), 4);

    // Ein Plan, dessen letzter Schritt scheitert, ändert nichts.
    let v3 = datei(r#"[{"vorne": "go", "hinten": "X"}, {"vorne": "dog", "hinten": "Hund"}]"#);
    let mut plan = vorschau(b, &v3, &herkunft).await.unwrap().plan;
    let inhalt = plan.kapitel[0].bloecke[0].aendern[0].1.clone();
    plan.kapitel[0].bloecke[0]
        .aendern
        .push((KarteId::from_trusted(999_999), inhalt));
    assert!(b.einspielen(&plan, jetzt).await.is_err());
    assert_eq!(
        b.karte(go_id).await.unwrap().unwrap().definition,
        "gehen, fahren"
    );
    assert_eq!(b.karten_des_blocks(block_id).await.unwrap().len(), 2);
}

/// Nur SQLite: das Importprotokoll hat je gelungenem Einspielen eine Zeile, ein gescheitertes keine.
#[tokio::test]
async fn sqlite_einspielen_protokolliert() {
    let b = wegwerf().await;
    einspielen(&b).await;
    let zeilen: Vec<(String, String, String, i64, i64)> = sqlx::query_as(
        "SELECT dateiname, datei_hash, status, anzahl_karten, anzahl_bloecke
         FROM karteikarten_importlog ORDER BY id",
    )
    .fetch_all(b.pool())
    .await
    .unwrap();
    assert_eq!(zeilen.len(), 3);
    assert_eq!(
        zeilen[0],
        (
            "vertrag.json".into(),
            "abc123".into(),
            "success".into(),
            2,
            1
        )
    );
}

macro_rules! faelle {
    ($modul:ident, $neu:expr) => {
        mod $modul {
            use super::*;

            faelle!(@fall $neu, lernstoff_lesen, kartenstaende, antwort_buchen,
                lernergebnisse_zwischen, statistik_und_profil, blockwahl, uebungssets,
                lehrwerk_und_einheit, sortierung_byteweise, zugang, offline_abgleich, pflege,
                kontenpflege, sicherung, einspielen);
        }
    };
    (@fall $neu:expr, $($fall:ident),+) => {
        $(
            #[tokio::test]
            async fn $fall() {
                let b = $neu.await;
                super::$fall(&b).await;
            }
        )+
    };
}

faelle!(speicher, async { Speicher::neu() });
faelle!(sqlite, wegwerf());
