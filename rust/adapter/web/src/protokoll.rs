//! Das Protokoll der Rust-Fassung: dünne Hülle über `tracing` (KK-42). Wohin die Ereignisse gehen,
//! entscheidet allein `app` beim Start (`chassis_logs::einrichten`): als JSON-Zeile in die Logdatei
//! `KK_LOGDATEI` (nicht blockierend, rotiert, Geheimnisse geschwärzt) und auf stderr (Docker-Log).
//! Die Systemseite „Logs“ liest die Datei mit `chassis_system::logs::DateiTail`.
//!
//! Die Django-Fassung schrieb nur auf die Konsole; eine Datei ist neu (Flotte: Logs persistent).

use std::path::PathBuf;
use std::sync::OnceLock;

static DATEI: OnceLock<PathBuf> = OnceLock::new();

/// Merkt sich die Logdatei für die Systemseite „Logs“ (einmal beim Start). Geschrieben wird sie von
/// `chassis_logs`, nicht hier.
pub fn datei_setzen(pfad: PathBuf) {
    let _ = DATEI.set(pfad);
}

/// Die Logdatei, die die Systemseite liest, falls es eine gibt.
pub fn datei() -> Option<&'static PathBuf> {
    DATEI.get()
}

pub fn info(ziel: &str, text: &str) {
    ereignis(ziel, tracing::Level::INFO, text);
}

pub fn warnung(ziel: &str, text: &str) {
    ereignis(ziel, tracing::Level::WARN, text);
}

pub fn fehler(ziel: &str, text: &str) {
    ereignis(ziel, tracing::Level::ERROR, text);
}

// `target:` muss zur Übersetzungszeit feststehen; deshalb die feste Liste der Teile des Dienstes.
fn ereignis(ziel: &str, stufe: tracing::Level, text: &str) {
    macro_rules! zeile {
        ($t:literal) => {
            match stufe {
                tracing::Level::ERROR => tracing::error!(target: $t, "{text}"),
                tracing::Level::WARN => tracing::warn!(target: $t, "{text}"),
                _ => tracing::info!(target: $t, "{text}"),
            }
        };
    }
    match ziel {
        "start" => zeile!("karteikarten::start"),
        "web" => zeile!("karteikarten::web"),
        _ => zeile!("karteikarten"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chassis_logs::{Einstellungen, Ziel, einrichten};
    use chassis_system::logs::{DateiTail, Filter, LogQuelle, Stufe};
    use tracing_subscriber::layer::SubscriberExt as _;

    #[test]
    fn zeilen_landen_in_der_datei_und_die_systemseite_liest_sie() {
        let ordner =
            std::env::temp_dir().join(format!("karteikarten-protokoll-{}", std::process::id()));
        let pfad = ordner.join("logs/karteikarten.log");
        let (schicht, wache, ziel) = einrichten(&Einstellungen::datei(&pfad));
        assert_eq!(ziel, Ziel::Datei(pfad.clone()));
        tracing::subscriber::with_default(tracing_subscriber::registry().with(schicht), || {
            info("start", "horcht auf 0.0.0.0:8000");
            fehler(
                "web",
                "Fehler: kaputt \"in Anführungszeichen\" Bearer abc123",
            );
            warnung("start", "KK_GEHEIMNIS fehlt");
        });
        wache.leeren();
        let roh = DateiTail::neu(&pfad).letzte_zeilen(10).unwrap_or_default();
        let zeilen = Filter::default().anwenden(&roh);
        assert_eq!(zeilen.len(), 3, "{roh:?}");
        // Neueste zuerst.
        assert_eq!(zeilen[2].stufe, Stufe::Info);
        assert_eq!(zeilen[2].quelle, "karteikarten::start");
        assert_eq!(zeilen[1].stufe, Stufe::Fehler);
        assert!(zeilen[1].text.contains("\"in Anführungszeichen\""));
        assert!(!zeilen[1].text.contains("abc123"), "{}", zeilen[1].text);
        assert_eq!(zeilen[0].stufe, Stufe::Warnung);
        assert!(zeilen[0].zeit.ends_with('Z'));
        drop(wache);
        let _ = std::fs::remove_dir_all(ordner);
    }
}
