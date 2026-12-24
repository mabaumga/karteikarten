//! Verdrahtung der Rust-Fassung: liest die Umgebung, baut die Adapter, startet den Server.
//! Fachlichkeit steht hier nie (L2-rust-hex). Der Server kommt mit Welle 3 (KK-34); bis dahin
//! prüft das Programm nur seine Konfiguration und meldet die Version.

use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    if std::env::args().nth(1).as_deref() == Some("--version") {
        println!("karteikarten {VERSION}");
        return ExitCode::SUCCESS;
    }
    starten()
}

#[cfg(feature = "demo")]
fn starten() -> ExitCode {
    let _speicher = karteikarten_db_memory::Speicher::neu();
    eprintln!("karteikarten {VERSION}: Demo mit Speicher-Adapter; der Server folgt in Welle 3.");
    ExitCode::FAILURE
}

#[cfg(not(feature = "demo"))]
fn starten() -> ExitCode {
    // Pflichtvariable ohne stillen Standardwert: fehlt sie, bricht der Start laut ab.
    match std::env::var("KK_DATENBANK_URL") {
        Ok(url) if !url.trim().is_empty() => {
            eprintln!("karteikarten {VERSION}: der Server folgt in Welle 3.");
            ExitCode::FAILURE
        }
        _ => {
            eprintln!("karteikarten {VERSION}: KK_DATENBANK_URL fehlt, Start abgebrochen.");
            ExitCode::FAILURE
        }
    }
}
