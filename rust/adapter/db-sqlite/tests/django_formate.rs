//! Liest, was die Django-Fassung schreibt: Zeitpunkte mit und ohne Mikrosekunden, Tage, 0/1 und
//! JSON in `feld_konfiguration`. Die Zeilen entstehen per SQL wie in der Saat der HTTP-Szenarien.

use chrono::NaiveDate;
use karteikarten_db_sqlite::Sqlite;
use karteikarten_domain::id::{BenutzerId, KarteId, LernblockId};
use karteikarten_domain::ports::{Lernstand, Lernstoff};

async fn datei(name: &str) -> Sqlite {
    let pfad = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("formate-{name}-{}.sqlite3", std::process::id()));
    match Sqlite::neu_aus_schema(&pfad).await {
        Ok(s) => s,
        Err(e) => panic!("{e}"),
    }
}

async fn sql(s: &Sqlite, anweisung: &'static str) {
    if let Err(e) = sqlx::raw_sql(anweisung).execute(s.pool()).await {
        panic!("{anweisung}: {e}");
    }
}

const SAAT: &str = "
INSERT INTO auth_user (id, password, is_superuser, username, first_name, last_name, email,
    is_staff, is_active, date_joined) VALUES (7, '', 0, 'lena', '', '', '', 0, 1, '2026-12-24 08:00:00');
INSERT INTO karteikarten_lernblock (id, name, beschreibung, bidirektional, thema, lehrbuch,
    feld_konfiguration, import_quelle, import_hash, erstellt_am, aktualisiert_am)
    VALUES (3, 'Vokabeln', '', 1, '', '', '{\"vorderseite\": \"Englisch\", \"rueckseite\": 4}', '', '',
    '2026-12-24 08:00:00.5', '2026-12-24 08:00:00');
INSERT INTO karteikarten_karteikarte (id, lernblock_id, begriff, definition, beispiele, beispiel_json,
    zusatz_label, zusatz_wert, zusatz_json, tags, seite, fach, naechste_wiederholung, erstellt_am,
    aktualisiert_am) VALUES (5, 3, 'dog', 'Hund', '', '{}', '', '', '{}', '[]', '', 1, '2026-12-24',
    '2026-12-24 08:00:00', '2026-12-24 08:00:00');
INSERT INTO karteikarten_benutzerkartestatus (fach, naechste_wiederholung, benutzer_id, karte_id)
    VALUES (3, '2026-12-28', 7, 5);
INSERT INTO karteikarten_lernergebnis (modus, richtig, zeitstempel, karte_id, benutzer_id) VALUES
    ('klassisch', 1, '2026-12-24 09:00:00', 5, 7),
    ('tippen', 0, '2026-12-24 09:00:00.250000', 5, 7),
    ('klassisch', 1, '2026-12-24 10:00:00', 5, NULL);
";

#[tokio::test]
async fn zeilen_im_django_format_lesen() {
    let s = datei("lesen").await;
    sql(&s, SAAT).await;
    let lena = BenutzerId::from_trusted(7);
    let karte = KarteId::from_trusted(5);

    let block = s
        .lernblock(LernblockId::from_trusted(3))
        .await
        .unwrap()
        .unwrap()
        .block;
    assert!(block.bidirektional);
    assert_eq!(block.vorderseite.as_deref(), Some("Englisch"));
    assert_eq!(
        block.rueckseite, None,
        "kein Text: Rückfall auf „Definition“"
    );

    let stand = s.kartenstaende(lena, &[karte]).await.unwrap();
    assert_eq!(stand[0].stufe.get(), 3);
    assert_eq!(
        stand[0].naechste_wiederholung,
        NaiveDate::from_ymd_opt(2026, 12, 28).unwrap()
    );

    let e = s.lernergebnisse(lena, &[karte]).await.unwrap();
    assert_eq!(
        e.len(),
        2,
        "Zeilen ohne Konto zählen nicht (widersprueche.md Nr. 9)"
    );
    assert_eq!(
        e[1].zeitstempel.and_utc().timestamp_subsec_micros(),
        250_000
    );
    assert!(e[0].richtig && !e[1].richtig);

    // Grenze mit Bruchteil: 09:00:00.25 liegt nach 09:00:00.1, die volle Sekunde davor.
    let von = NaiveDate::from_ymd_opt(2026, 12, 24)
        .and_then(|d| d.and_hms_micro_opt(9, 0, 0, 100_000))
        .unwrap();
    let bis = von + chrono::Duration::hours(1);
    let spaeter = s
        .lernergebnisse_zwischen(lena, von, bis, None)
        .await
        .unwrap();
    assert_eq!(
        spaeter.iter().map(|e| e.modus.as_str()).collect::<Vec<_>>(),
        vec!["tippen"]
    );
}

#[tokio::test]
async fn geschriebene_zeitpunkte_im_django_format() {
    let s = datei("schreiben").await;
    sql(&s, SAAT).await;
    s.blockwahl_aendern(
        BenutzerId::from_trusted(7),
        &[LernblockId::from_trusted(3)],
        &[],
    )
    .await
    .unwrap();
    let (zeit,): (String,) =
        sqlx::query_as("SELECT hinzugefuegt_am FROM karteikarten_benutzerlernblock")
            .fetch_one(s.pool())
            .await
            .unwrap();
    // `YYYY-MM-DD HH:MM:SS` mit optional genau sechs Nachkommastellen, wie `str(datetime)`.
    assert!(zeit.len() == 19 || zeit.len() == 26, "{zeit}");
    assert_eq!(&zeit[10..11], " ");
}
