//! Wächter gegen neue Django-Migrationen (W2a): Der Schema-Abzug `schema/django.sql` gilt nur für
//! die Migrationen, deren Prüfsummen in `schema/migrationen.sha256` stehen. Kommt eine dazu oder
//! ändert sich eine, schlägt dieser Test fehl; dann `rust/scripts/schema-abzug.sh` und
//! `rust/scripts/sqlx-cache.sh` ausführen und die Abfragen gegen das neue Schema prüfen.

use std::collections::BTreeMap;
use std::path::Path;

use sha2::{Digest, Sha256};

fn erwartet() -> BTreeMap<String, String> {
    include_str!("../schema/migrationen.sha256")
        .lines()
        .filter_map(|z| z.split_once("  "))
        .map(|(summe, datei)| (datei.to_string(), summe.to_string()))
        .collect()
}

#[test]
fn keine_neue_oder_geaenderte_django_migration() {
    let ordner = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../src/karteikarten/migrations");
    let Ok(eintraege) = std::fs::read_dir(&ordner) else {
        // Ohne Django-Fassung (etwa im Docker-Kontext rust/) gibt es nichts zu vergleichen.
        eprintln!("Wächter übersprungen: {} fehlt", ordner.display());
        return;
    };
    let mut ist = BTreeMap::new();
    for e in eintraege.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('0') && name.ends_with(".py") {
            let inhalt = std::fs::read(e.path()).unwrap_or_default();
            let summe: String = Sha256::digest(&inhalt)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect();
            ist.insert(name, summe);
        }
    }
    assert_eq!(
        ist,
        erwartet(),
        "Django-Migrationen weichen vom Schema-Abzug ab: rust/scripts/schema-abzug.sh ausführen"
    );
}

#[test]
fn der_abzug_kennt_die_tabellen_der_fachlichkeit() {
    let schema = karteikarten_db_sqlite::DJANGO_SCHEMA;
    for tabelle in [
        "auth_user",
        "karteikarten_lernblock",
        "karteikarten_karteikarte",
        "karteikarten_benutzerkartestatus",
        "karteikarten_test_karten",
    ] {
        assert!(
            schema.contains(&format!("CREATE TABLE \"{tabelle}\"")),
            "{tabelle}"
        );
    }
    assert!(
        !schema.contains("rs_"),
        "eigene Tabellen gehören nach rs.sql"
    );
}
