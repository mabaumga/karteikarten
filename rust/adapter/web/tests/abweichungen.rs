//! Was die HTTP-Szenarien nur für Django festhalten oder gar nicht prüfen: die bewussten
//! Abweichungen der Rust-Fassung (ADR 0002 Nr. 4 und 8) und die Login-Sperre. Gegen den
//! Speicher-Adapter, ohne Server.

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

const KENNWORT: &str = "richtig-1234";

fn app(hinter_proxy: bool) -> axum::Router {
    let speicher = Speicher::neu();
    let lena = speicher.benutzer_anlegen("lena", false).unwrap();
    let hash = chassis_hash();
    speicher.zugang_setzen(lena, &hash, true).unwrap();
    let umwelt = TestUmwelt::am(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
    let anwendung = Anwendung::neu(Arc::new(speicher), Arc::new(umwelt));
    let ok: Pruefung = Arc::new(|| Box::pin(async { Ok(()) }));
    let mut e = Einstellungen::neu("0.1.0", ok);
    e.hinter_proxy = hinter_proxy;
    e.geheimnis = b"test".to_vec();
    e.kennwort_runden = 1_000;
    router(anwendung, e)
}

/// Hash im Django-Format mit wenigen Runden (die Prüfung liest die Runden aus dem Hash).
fn chassis_hash() -> String {
    chassis_zugang::kennwort::hashen(KENNWORT, "salzsalz", 1_000)
}

async fn abrufen(app: &axum::Router, pfad: &str) -> axum::response::Response {
    app.clone()
        .oneshot(Request::get(pfad).body(Body::empty()).unwrap())
        .await
        .unwrap()
}

fn set_cookies(r: &axum::response::Response) -> Vec<String> {
    r.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap_or("").to_string())
        .collect()
}

/// Token und CSRF-Cookie von der Anmeldeseite.
async fn token(app: &axum::Router) -> (String, String) {
    let r = abrufen(app, "/login/").await;
    let cookie = set_cookies(&r)[0].split(';').next().unwrap().to_string();
    let text =
        String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap();
    let wert = text
        .split("name=\"csrfmiddlewaretoken\" value=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_string();
    (cookie, wert)
}

async fn anmelden(app: &axum::Router, kennwort: &str) -> StatusCode {
    let (cookie, t) = token(app).await;
    let rumpf = format!("csrfmiddlewaretoken={t}&username=lena&password={kennwort}");
    app.clone()
        .oneshot(
            Request::post("/login/")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(rumpf))
                .unwrap(),
        )
        .await
        .unwrap()
        .status()
}

#[tokio::test]
async fn csp_ohne_inline_skripte() {
    let r = abrufen(&app(false), "/login/").await;
    let csp = r.headers()["content-security-policy"].to_str().unwrap();
    assert!(csp.contains("script-src 'self'"), "{csp}");
    assert_eq!(r.headers()["x-frame-options"], "DENY");
    assert_eq!(r.headers()["cross-origin-opener-policy"], "same-origin");
}

#[tokio::test]
async fn hinter_dem_proxy_tragen_beide_cookies_secure() {
    let app = app(true);
    let r = abrufen(&app, "/login/").await;
    assert!(
        set_cookies(&r)[0].ends_with("; Secure"),
        "{:?}",
        set_cookies(&r)
    );
    let (cookie, t) = token(&app).await;
    let r = app
        .clone()
        .oneshot(
            Request::post("/login/")
                .header(header::COOKIE, cookie)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(format!(
                    "csrfmiddlewaretoken={t}&username=lena&password={KENNWORT}"
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FOUND);
    // Seit W6 setzt die Anmeldung auch ein neues `csrftoken` (Widerspruch Nr. 31), vor `sessionid`.
    let alle = set_cookies(&r);
    let sitzung: Vec<&String> = alle
        .iter()
        .filter(|c| c.starts_with("sessionid="))
        .collect();
    assert_eq!(sitzung.len(), 1);
    assert!(sitzung[0].contains("HttpOnly"));
    assert!(sitzung[0].ends_with("; Secure"));
    assert!(
        alle.iter()
            .any(|c| c.starts_with("csrftoken=") && c.ends_with("; Secure"))
    );
    assert!(!set_cookies(&abrufen(&self::app(false), "/login/").await)[0].contains("Secure"));
}

#[tokio::test]
async fn nach_fuenf_fehlversuchen_ist_die_anmeldung_gesperrt() {
    let app = app(false);
    for _ in 0..4 {
        assert_eq!(anmelden(&app, "falsch").await, StatusCode::OK);
    }
    assert_eq!(
        anmelden(&app, "falsch").await,
        StatusCode::TOO_MANY_REQUESTS,
        "schon der fünfte"
    );
    assert_eq!(
        anmelden(&app, KENNWORT).await,
        StatusCode::TOO_MANY_REQUESTS,
        "auch das richtige Kennwort, bis die Sperre abläuft"
    );
}

#[tokio::test]
async fn ein_erfolg_setzt_die_fehlversuche_zurueck() {
    let app = app(false);
    for _ in 0..4 {
        anmelden(&app, "falsch").await;
    }
    assert_eq!(anmelden(&app, KENNWORT).await, StatusCode::FOUND);
    assert_eq!(anmelden(&app, "falsch").await, StatusCode::OK);
}

#[tokio::test]
async fn den_django_admin_gibt_es_nicht() {
    assert_eq!(
        abrufen(&app(false), "/admin/").await.status(),
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        abrufen(&app(false), "/lernblock/abc/").await.status(),
        StatusCode::NOT_FOUND
    );
}
