//! PWA-Auslieferung der Rust-Fassung (Welle 4, KK-35), soweit die HTTP-Szenarien sie nicht prüfen:
//! `no-cache` am Service Worker, die statischen Dateien unter `/static/` (offen, auch bei Pflicht
//! zum Kennwortwechsel, mit Sicherheits-Headern) und 404 für Unbekanntes.

#![allow(
    clippy::unwrap_used,
    reason = "Hilfsfunktionen der Tests, ein Fehler soll den Test abbrechen"
)]

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use chrono::NaiveDate;
use http_body_util::BodyExt;
use karteikarten_db_memory::Speicher;
use karteikarten_domain::anwendung::fassade::Anwendung;
use karteikarten_umwelt_test::TestUmwelt;
use karteikarten_web::{Einstellungen, Pruefung, router};
use tower::ServiceExt;

fn app() -> axum::Router {
    let umwelt = TestUmwelt::am(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
    let anwendung = Anwendung::neu(Arc::new(Speicher::neu()), Arc::new(umwelt));
    let ok: Pruefung = Arc::new(|| Box::pin(async { Ok(()) }));
    router(anwendung, Einstellungen::neu("0.1.0", ok))
}

async fn abrufen(pfad: &str) -> axum::response::Response {
    app()
        .oneshot(Request::get(pfad).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

fn kopf(r: &axum::response::Response, name: header::HeaderName) -> &str {
    r.headers()
        .get(name)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
}

#[tokio::test]
async fn service_worker_wird_nicht_zwischengespeichert() {
    let r = abrufen("/sw.js").await;
    assert_eq!(r.status(), StatusCode::OK);
    assert_eq!(kopf(&r, header::CACHE_CONTROL), "no-cache");
    let text = r.into_body().collect().await.unwrap().to_bytes();
    assert!(
        String::from_utf8_lossy(&text).contains("karteikarten-rs-v1"),
        "eigener Cache-Name"
    );
}

#[tokio::test]
async fn bootstrap_kommt_aus_static() {
    for (pfad, art) in [
        ("/static/bootstrap/5.3.2/bootstrap.min.css", "text/css"),
        (
            "/static/bootstrap/5.3.2/bootstrap.bundle.min.js",
            "application/javascript",
        ),
        (
            "/static/bootstrap-icons/1.11.1/bootstrap-icons.css",
            "text/css",
        ),
        (
            "/static/bootstrap-icons/1.11.1/fonts/bootstrap-icons.woff2",
            "font/woff2",
        ),
        ("/static/symbole/symbol-192.png", "image/png"),
    ] {
        let r = abrufen(pfad).await;
        assert_eq!(r.status(), StatusCode::OK, "{pfad}");
        assert!(kopf(&r, header::CONTENT_TYPE).starts_with(art), "{pfad}");
        assert!(
            kopf(&r, header::CACHE_CONTROL).starts_with("public"),
            "{pfad}"
        );
        assert!(
            r.headers().contains_key(header::CONTENT_SECURITY_POLICY),
            "{pfad}: Sicherheits-Header"
        );
    }
}

#[tokio::test]
async fn unbekanntes_unter_static_ist_404() {
    for pfad in [
        "/static/",
        "/static/gibt-es-nicht.css",
        "/static/bootstrap/5.3.2/../../symbole/symbol.svg",
    ] {
        assert_eq!(
            abrufen(pfad).await.status(),
            StatusCode::NOT_FOUND,
            "{pfad}"
        );
    }
}

#[tokio::test]
async fn manifest_nennt_symbole_als_dateien() {
    let r = abrufen("/manifest.json").await;
    let text = r.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&text);
    assert!(text.contains("/static/symbole/symbol-512.png"));
    assert!(!text.contains("data:"));
}
