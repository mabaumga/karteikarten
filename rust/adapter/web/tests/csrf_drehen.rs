//! Anmeldung dreht das CSRF-Geheimnis wie Djangos `login()` (`rotate_token`): Ein vor der Anmeldung
//! gesehenes Token gilt danach nicht mehr (gefunden in der Schreib-Probe, W6).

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
    Aufbau {
        app: router(anwendung, e),
    }
}

async fn text(r: axum::response::Response) -> String {
    String::from_utf8(r.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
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

fn cookie(r: &axum::response::Response, name: &str) -> Option<String> {
    r.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_string())
        .find(|c| c.starts_with(&format!("{name}=")))
}

#[tokio::test]
async fn anmeldung_setzt_ein_neues_csrf_geheimnis() {
    let a = aufbau();
    let r = a
        .app
        .clone()
        .oneshot(Request::get("/login/").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let alt = cookie(&r, "csrftoken").unwrap();
    let token = token_aus(&text(r).await);
    let r = a
        .app
        .clone()
        .oneshot(
            Request::post("/login/")
                .header(header::COOKIE, &alt)
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(format!(
                    "csrfmiddlewaretoken={token}&username=lena&password={KENNWORT}"
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FOUND);
    let neu = cookie(&r, "csrftoken").unwrap();
    let sitzung = cookie(&r, "sessionid").unwrap();
    assert_ne!(alt, neu);
    // Das alte Token passt nicht zum neuen Cookie: 403 wie Django.
    let r = a
        .app
        .clone()
        .oneshot(
            Request::post("/profil/")
                .header(header::COOKIE, format!("{neu}; {sitzung}"))
                .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(Body::from(format!(
                    "csrfmiddlewaretoken={token}&first_name=X"
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FORBIDDEN);
}
