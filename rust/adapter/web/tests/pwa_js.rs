//! Die JS-Tests unter `tests/js/` (KK-38: eine Umleitung zur Anmeldung ist kein erfolgreiches
//! Hochladen) laufen gegen die Dateien der Rust-Fassung (`pwa/`). Die Testdateien suchen `sync.js`
//! am Ort der Django-Fassung; der Test baut diesen Ort in einem Wegwerf-Verzeichnis nach und legt
//! dort die Rust-Datei ab. Ohne `node` schlägt der Test fehl, statt still zu fehlen.

use std::path::{Path, PathBuf};
use std::process::Command;

fn wurzel() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

#[test]
fn js_tests_gegen_die_rust_dateien() -> Result<(), Box<dyn std::error::Error>> {
    let quelle = wurzel().join("tests/js");
    let ziel =
        Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("pwa-js-{}", std::process::id()));
    let tests = ziel.join("tests/js");
    let django_ort = ziel.join("src/karteikarten/templates/karteikarten/js");
    std::fs::create_dir_all(&tests)?;
    std::fs::create_dir_all(&django_ort)?;
    let mut anzahl = 0;
    for eintrag in std::fs::read_dir(&quelle)? {
        let pfad = eintrag?.path();
        if pfad.extension().is_some_and(|e| e == "mjs")
            && let Some(name) = pfad.file_name()
        {
            std::fs::copy(&pfad, tests.join(name))?;
            anzahl += 1;
        }
    }
    assert!(anzahl > 0, "keine JS-Tests unter tests/js/");
    for datei in ["sync.js", "db.js", "offline-learning.js"] {
        std::fs::copy(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("pwa")
                .join(datei),
            django_ort.join(datei),
        )?;
    }
    let lauf = Command::new("node").arg("--test").arg(&tests).output();
    let _ = std::fs::remove_dir_all(&ziel);
    let lauf = lauf.map_err(|e| format!("node fehlt (Node.js >= 20 nötig): {e}"))?;
    assert!(
        lauf.status.success(),
        "{}{}",
        String::from_utf8_lossy(&lauf.stdout),
        String::from_utf8_lossy(&lauf.stderr)
    );
    Ok(())
}
