//! Das Protokoll der Rust-Fassung (KK-41): jede Zeile auf stderr (Docker-Log) und, wenn
//! `KK_LOGDATEI` gesetzt ist, als JSON-Zeile angehängt an diese Datei. Die Systemseite „Logs“
//! liest die Datei mit `chassis_system::logs::DateiTail` (Format `{"timestamp", "level",
//! "target", "message"}`, wie `Zeile::lesen` es kennt).
//!
//! Die Django-Fassung schrieb nur auf die Konsole; eine Datei ist neu (Flotte: Logs persistent).

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

static DATEI: OnceLock<PathBuf> = OnceLock::new();
static SPERRE: Mutex<()> = Mutex::new(());

/// Legt die Logdatei fest (einmal beim Start; spätere Aufrufe ändern nichts). Das Verzeichnis
/// wird angelegt, falls es fehlt.
pub fn datei_setzen(pfad: PathBuf) {
    if let Some(ordner) = pfad.parent() {
        let _ = std::fs::create_dir_all(ordner);
    }
    let _ = DATEI.set(pfad);
}

/// Die festgelegte Logdatei, falls es eine gibt.
pub fn datei() -> Option<&'static PathBuf> {
    DATEI.get()
}

fn zeitstempel() -> String {
    let jetzt = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let sekunden = i64::try_from(jetzt.as_secs()).unwrap_or_default();
    chrono::DateTime::from_timestamp(sekunden, jetzt.subsec_nanos())
        .map(|t| t.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string())
        .unwrap_or_default()
}

/// Eine Zeile: `stufe` wie `INFO`, `WARN`, `ERROR`; `ziel` der Teil des Dienstes.
pub fn schreiben(stufe: &str, ziel: &str, text: &str) {
    eprintln!("karteikarten {stufe} {ziel}: {text}");
    let Some(pfad) = DATEI.get() else { return };
    let zeile = serde_json::json!({
        "timestamp": zeitstempel(),
        "level": stufe,
        "target": ziel,
        "message": text,
    });
    let _sperre = SPERRE.lock();
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(pfad)
    {
        let _ = writeln!(f, "{zeile}");
    }
}

pub fn info(ziel: &str, text: &str) {
    schreiben("INFO", ziel, text);
}

pub fn warnung(ziel: &str, text: &str) {
    schreiben("WARN", ziel, text);
}

pub fn fehler(ziel: &str, text: &str) {
    schreiben("ERROR", ziel, text);
}
