//! Systemseiten aus dem Chassis (KK-41) über HTTP: Zugang nur für Mitarbeiter, Rahmen der App,
//! Menü, Changelog, `status.json` nur mit Token, `/system/` leitet auf `/system`. Gegen den
//! Speicher-Adapter, ohne Server. Django hatte keine Systemseiten, deshalb stehen die Fälle hier und
//! nicht in `features/http/` (wie beim JSON-Upload).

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

struct Aufbau {
    app: axum::Router,
}

fn aufbau() -> Aufbau {
    let speicher = Arc::new(Speicher::neu());
    let hash = chassis_zugang::kennwort::hashen(KENNWORT, "salzsalz", 1_000);
    for (name, mitarbeiter) in [("chef", true), ("lena", false)] {
        let id = speicher.benutzer_anlegen(name, mitarbeiter).unwrap();
        speicher.zugang_setzen(id, &hash, true).unwrap();
    }
    let umwelt = TestUmwelt::am(NaiveDate::from_ymd_opt(2026, 12, 24).unwrap());
    let anwendung = Anwendung::neu(Arc::clone(&speicher), Arc::new(umwelt));
    let ok: Pruefung = Arc::new(|| Box::pin(async { Ok(()) }));
    let mut e = Einstellungen::neu("0.1.0", ok);
    e.hinter_proxy = false;
    e.geheimnis = b"test".to_vec();
    e.kennwort_runden = 1_000;
    e.tiefen_token = Some("tief-geheim".to_string());
    Aufbau {
        app: router(anwendung, e),
    }
}

async fn text(r: axum::response::Response) -> String {
    String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

fn ziel(r: &axum::response::Response) -> String {
    r.headers()
        .get(header::LOCATION)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default()
}

fn token_aus(seite: &str) -> String {
    seite
        .split("name=\"csrfmiddlewaretoken\" value=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap()
        .to_string()
}

/// Ein angemeldetes Konto: Cookies (Sitzung, CSRF) und ein gültiges Token.
struct Konto {
    cookies: String,
}

async fn anmelden(app: &axum::Router, name: &str) -> Konto {
    let r = app
        .clone()
        .oneshot(Request::get("/login/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let csrf = r.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let token = token_aus(&text(r).await);
    let r = app
        .clone()
        .oneshot(
            Request::post("/login/")
                .header(header::COOKIE, &csrf)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(format!(
                    "csrfmiddlewaretoken={token}&username={name}&password={KENNWORT}"
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FOUND, "Anmeldung {name}");
    let sitzung = r
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string())
        .find(|c| c.starts_with("sessionid="))
        .unwrap();
    Konto {
        cookies: format!("{csrf}; {sitzung}"),
    }
}

impl Konto {
    async fn holen(&self, app: &axum::Router, pfad: &str) -> axum::response::Response {
        app.clone()
            .oneshot(
                Request::get(pfad)
                    .header(header::COOKIE, &self.cookies)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap()
    }
}

async fn anonym(app: &axum::Router, pfad: &str, kopf: Option<&str>) -> axum::response::Response {
    let mut r = Request::get(pfad);
    if let Some(k) = kopf {
        r = r.header(header::AUTHORIZATION, k);
    }
    app.clone()
        .oneshot(r.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn ohne_anmeldung_zur_anmeldeseite() {
    let a = aufbau();
    for (pfad, next) in [
        ("/system", "/system"),
        ("/system/logs", "/system/logs"),
        ("/system/changelog/", "/system/changelog/"),
    ] {
        let r = anonym(&a.app, pfad, None).await;
        assert!(r.status().is_redirection(), "{pfad}: {}", r.status());
        assert_eq!(ziel(&r), format!("/login/?next={next}"), "{pfad}");
    }
}

#[tokio::test]
async fn lernende_bekommen_403() {
    let a = aufbau();
    let lena = anmelden(&a.app, "lena").await;
    for pfad in [
        "/system",
        "/system/logs",
        "/system/status",
        "/system/umgebung",
    ] {
        let r = lena.holen(&a.app, pfad).await;
        assert_eq!(r.status(), StatusCode::FORBIDDEN, "{pfad}");
    }
}

#[tokio::test]
async fn mitarbeiter_sehen_die_seiten_im_rahmen() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    for (pfad, merkmal) in [
        ("/system", "Fassung"),
        ("/system/changelog", "Changelog"),
        ("/system/logs", "Logs"),
        ("/system/status", "Rechner"),
        ("/system/umgebung", "Umgebung"),
        ("/system/environment/", "Umgebung"),
    ] {
        let r = chef.holen(&a.app, pfad).await;
        assert_eq!(r.status(), StatusCode::OK, "{pfad}");
        assert_eq!(r.headers()[header::CACHE_CONTROL], "no-store", "{pfad}");
        assert!(
            r.headers().contains_key("content-security-policy"),
            "{pfad}: CSP fehlt"
        );
        let seite = text(r).await;
        assert!(seite.contains(merkmal), "{pfad}: {merkmal} fehlt");
        assert!(
            seite.contains("class=\"systemseiten\""),
            "{pfad}: Rahmen fehlt"
        );
        assert!(
            seite.contains("/static/karteikarten.css"),
            "{pfad}: basis.html fehlt"
        );
        assert!(
            seite.contains("/meine-lernbloecke/"),
            "{pfad}: Navigation fehlt"
        );
        assert!(!seite.contains("<script>"), "{pfad}: Inline-Skript");
        assert!(!seite.contains("style=\""), "{pfad}: style=");
    }
}

#[tokio::test]
async fn uebersicht_nennt_version_und_datenbank() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    let seite = text(chef.holen(&a.app, "/system").await).await;
    assert!(seite.contains("Karteikarten"));
    assert!(seite.contains("0.1.0"));
    assert!(seite.contains("datenbank"));
    assert!(seite.contains("Verbindung erfolgreich"));
}

#[tokio::test]
async fn changelog_ist_eingebettet() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    let seite = text(chef.holen(&a.app, "/system/changelog").await).await;
    assert!(seite.contains("chassis-markdown"));
    assert!(!seite.contains("kein Changelog"));
}

#[tokio::test]
async fn htmx_bekommt_nur_das_fragment() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    let r = a
        .app
        .clone()
        .oneshot(
            Request::get("/system/logs")
                .header(header::COOKIE, &chef.cookies)
                .header("hx-request", "true")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::OK);
    let seite = text(r).await;
    assert!(!seite.contains("<html"));
}

#[tokio::test]
async fn tiefenstatus_nur_mit_token() {
    let a = aufbau();
    assert_eq!(
        anonym(&a.app, "/system/status.json", None).await.status(),
        StatusCode::FORBIDDEN
    );
    assert_eq!(
        anonym(&a.app, "/system/status.json", Some("Bearer falsch"))
            .await
            .status(),
        StatusCode::FORBIDDEN
    );
    let r = anonym(&a.app, "/system/status.json", Some("Bearer tief-geheim")).await;
    assert_eq!(r.status(), StatusCode::OK);
    assert!(text(r).await.contains("datenbank"));
}

#[tokio::test]
async fn uebersicht_mit_schraegstrich_leitet_um() {
    let a = aufbau();
    let r = anonym(&a.app, "/system/", None).await;
    assert_eq!(r.status(), StatusCode::FOUND);
    assert_eq!(ziel(&r), "/system");
}

#[tokio::test]
async fn health_bleibt_der_django_vertrag() {
    let a = aufbau();
    let r = anonym(&a.app, "/health/", None).await;
    assert_eq!(r.status(), StatusCode::OK);
    let koerper = text(r).await;
    assert!(koerper.contains("\"datenbank\""));
    assert_eq!(
        anonym(&a.app, "/health", None).await.status(),
        StatusCode::MOVED_PERMANENTLY
    );
}
