//! Verdrahtung der Rust-Fassung: liest die Umgebung, baut die Adapter, startet den Server.
//! Fachlichkeit steht hier nie (L2-rust-hex).
//!
//! Umgebung: `KK_DATENBANK_URL` (Pflicht, `sqlite:///pfad`, die Datei der Django-Fassung),
//! `KK_ADRESSE` (Vorgabe `0.0.0.0:8000`), `KK_GEHEIMNIS` (CSRF-Ableitung, sonst zufällig je Start),
//! `KK_HINTER_PROXY` (`nein` schaltet `Secure` und `X-Forwarded-For` ab, Vorgabe `ja`),
//! `KK_KENNWORT_RUNDEN` (Runden neuer Hashes, Vorgabe wie Django 1.500.000),
//! `KK_SICHERUNG` (Verzeichnis der Sicherungsdateien, Vorgabe `backup` neben der Datenbankdatei),
//! `KK_LOGDATEI` (Protokoll als JSON-Zeilen für die Systemseite „Logs“, Vorgabe
//! `logs/karteikarten.log` neben der Datenbankdatei), `HEALTH_DEEP_TOKEN` (Bearer-Token für
//! `/system/status.json`, ohne bleibt er zu), `KK_GIT_SHA` und `KK_BUILD_TIMESTAMP` (setzt das Image).
//! `karteikarten --health` fragt `/health/` der laufenden Instanz ab (für Docker).

use std::net::SocketAddr;
use std::process::ExitCode;
use std::sync::Arc;

use karteikarten_domain::anwendung::fassade::Anwendung;
use karteikarten_domain::ports::Bestaende;
use karteikarten_umwelt_system::SystemUmwelt;
use karteikarten_web::{Einstellungen, Pruefung, protokoll};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn umgebung(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|w| !w.trim().is_empty())
}

fn adresse() -> String {
    umgebung("KK_ADRESSE").unwrap_or_else(|| "0.0.0.0:8000".to_string())
}

/// Ein Pfad aus der Umgebung, sonst `name` neben der Datenbankdatei (wie Djangos `data/…`).
fn neben_datenbank(variable: &str, name: &str) -> std::path::PathBuf {
    if let Some(p) = umgebung(variable) {
        return p.into();
    }
    let datei = umgebung("KK_DATENBANK_URL")
        .and_then(|u| u.strip_prefix("sqlite:").map(str::to_string))
        .map(|p| p.trim_start_matches("//").to_string());
    datei
        .as_deref()
        .and_then(|p| std::path::Path::new(p).parent())
        .map_or_else(|| std::path::Path::new("data").join(name), |d| d.join(name))
}

fn einstellungen(datenbank: Pruefung) -> Result<Einstellungen, String> {
    let mut e = Einstellungen::neu(VERSION, datenbank);
    e.hinter_proxy = umgebung("KK_HINTER_PROXY").as_deref() != Some("nein");
    e.geheimnis = umgebung("KK_GEHEIMNIS")
        .map(String::into_bytes)
        .unwrap_or_default();
    if e.geheimnis.is_empty() {
        protokoll::warnung(
            "start",
            "KK_GEHEIMNIS fehlt, CSRF-Geheimnis gilt nur bis zum Neustart.",
        );
    }
    e.sicherung = neben_datenbank("KK_SICHERUNG", "backup");
    e.commit = umgebung("KK_GIT_SHA").unwrap_or_default();
    e.gebaut = umgebung("KK_BUILD_TIMESTAMP").unwrap_or_default();
    e.tiefen_token = umgebung("HEALTH_DEEP_TOKEN");
    if let Some(r) = umgebung("KK_KENNWORT_RUNDEN") {
        e.kennwort_runden = r
            .parse()
            .map_err(|_| format!("KK_KENNWORT_RUNDEN ist keine Zahl: {r}"))?;
    }
    Ok(e)
}

async fn bedienen<B: Bestaende>(bestand: Arc<B>, e: Einstellungen) -> Result<(), String> {
    let anwendung = Anwendung::neu(bestand, Arc::new(SystemUmwelt::neu()));
    let app = karteikarten_web::router(anwendung, e);
    let ziel = adresse();
    let horcher = tokio::net::TcpListener::bind(&ziel)
        .await
        .map_err(|f| format!("{ziel}: {f}"))?;
    protokoll::info(
        "start",
        &format!("karteikarten {VERSION}: horcht auf {ziel}"),
    );
    axum::serve(
        horcher,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(beendet())
    .await
    .map_err(|f| f.to_string())
}

/// Wartet auf das Ende: SIGTERM (`docker stop`) oder SIGINT.
async fn beendet() {
    // SIGTERM (`docker stop`) und SIGINT beenden geordnet. Ohne SIGTERM-Handler liefe der
    // Server als PID 1 bis zum SIGKILL nach zehn Sekunden (KK-44). Scheitert das Abhören eines
    // Signals, endet der Server gleich: lieber sichtbar als hängend.
    let strg_c = tokio::signal::ctrl_c();
    match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
        Ok(mut term) => {
            tokio::select! {
                _ = strg_c => {}
                _ = term.recv() => {}
            }
        }
        Err(_) => {
            let _ = strg_c.await;
        }
    }
    protokoll::info("ende", "karteikarten endet (Signal)");
}

/// Hängt `tracing` an: Logdatei (JSON-Zeilen, `KK_LOGDATEI`, sonst `logs/karteikarten.log` neben der
/// Datenbank; dazu `KK_LOG_STUFE`, `KK_LOG_HOECHSTENS_MB`, `KK_LOG_AUFBEWAHREN`) und stderr (Docker-Log).
fn protokoll_einrichten() -> chassis_logs::Wache {
    use tracing_subscriber::layer::SubscriberExt as _;
    use tracing_subscriber::util::SubscriberInitExt as _;
    let mut einstellungen = chassis_logs::Einstellungen::aus_umgebung("KK");
    if einstellungen.datei.is_none() {
        einstellungen.datei = Some(neben_datenbank("KK_LOGDATEI", "logs/karteikarten.log"));
    }
    if let Some(pfad) = &einstellungen.datei {
        protokoll::datei_setzen(pfad.clone());
    }
    let (schicht, wache, ziel) = chassis_logs::einrichten(&einstellungen);
    // Fällt die Datei auf stderr zurück, schreibt `chassis_logs` selbst nach stderr; dann keine zweite Schicht.
    let stderr = matches!(ziel, chassis_logs::Ziel::Datei(_))
        .then(|| tracing_subscriber::fmt::layer().with_writer(std::io::stderr));
    tracing_subscriber::registry()
        .with(schicht)
        .with(stderr)
        .init();
    wache
}

#[cfg(not(feature = "demo"))]
async fn starten() -> Result<(), String> {
    // Pflichtvariable ohne stillen Standardwert: fehlt sie, bricht der Start laut ab.
    let url = umgebung("KK_DATENBANK_URL").ok_or("KK_DATENBANK_URL fehlt, Start abgebrochen.")?;
    let db = Arc::new(
        karteikarten_db_sqlite::Sqlite::oeffnen(&url)
            .await
            .map_err(|f| f.to_string())?,
    );
    let pruefer = Arc::clone(&db);
    let datenbank: Pruefung = Arc::new(move || {
        let db = Arc::clone(&pruefer);
        Box::pin(async move { db.erreichbar().await.map_err(|f| f.to_string()) })
    });
    bedienen(db, einstellungen(datenbank)?).await
}

#[cfg(feature = "demo")]
async fn starten() -> Result<(), String> {
    let datenbank: Pruefung = Arc::new(|| Box::pin(async { Ok(()) }));
    tracing::info!("karteikarten {VERSION}: Demo mit Speicher-Adapter, nichts wird gespeichert.");
    bedienen(
        Arc::new(karteikarten_db_memory::Speicher::neu()),
        einstellungen(datenbank)?,
    )
    .await
}

/// `GET /health/` der laufenden Instanz; Erfolg nur bei Status 200.
async fn gesund() -> Result<(), String> {
    let ziel = adresse().replace("0.0.0.0", "127.0.0.1");
    let mut s = tokio::net::TcpStream::connect(&ziel)
        .await
        .map_err(|f| f.to_string())?;
    s.write_all(b"GET /health/ HTTP/1.0\r\nHost: localhost\r\n\r\n")
        .await
        .map_err(|f| f.to_string())?;
    let mut antwort = Vec::new();
    s.read_to_end(&mut antwort)
        .await
        .map_err(|f| f.to_string())?;
    let text = String::from_utf8_lossy(&antwort);
    if text.starts_with("HTTP/1.1 200") || text.starts_with("HTTP/1.0 200") {
        Ok(())
    } else {
        Err(text.lines().next().unwrap_or("keine Antwort").to_string())
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    // Die Wache bis zum Ende halten: Beim Fallenlassen leert sie die Warteschlange der Logdatei,
    // auch die Fehlerzeile unten.
    let mut wache = None;
    let ergebnis = match std::env::args().nth(1).as_deref() {
        Some("--version") => {
            println!("karteikarten {VERSION}");
            Ok(())
        }
        Some("--health") => gesund().await,
        _ => {
            wache = Some(protokoll_einrichten());
            starten().await
        }
    };
    match ergebnis {
        Ok(()) => ExitCode::SUCCESS,
        Err(f) => {
            protokoll::fehler("start", &format!("karteikarten {VERSION}: {f}"));
            drop(wache);
            ExitCode::FAILURE
        }
    }
}
