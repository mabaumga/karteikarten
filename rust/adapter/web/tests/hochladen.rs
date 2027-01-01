//! JSON-Upload über HTTP (Paket 5f, KK-18, KK-40): Formular, Vorschau, Bestätigung, Ergebnis,
//! Zugang nur für Mitarbeiter, Grenzen und Fehlermeldungen ohne Dateiinhalt. Gegen den
//! Speicher-Adapter, ohne Server; die HTTP-Szenarien in `features/http/` kennen den Upload nicht
//! (Django hat keinen).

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
use karteikarten_domain::leitner::Stufe;
use karteikarten_domain::ports::{Lernstand, Lernstoff};
use karteikarten_umwelt_test::TestUmwelt;
use karteikarten_web::{Einstellungen, Pruefung, router};
use tower::ServiceExt;

const KENNWORT: &str = "richtig-1234";
const GRENZE: &str = "----grenze7";

struct Aufbau {
    app: axum::Router,
    speicher: Arc<Speicher>,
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
        speicher,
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

fn feld_aus(seite: &str, name: &str) -> String {
    seite
        .split(&format!("name=\"{name}\" value=\""))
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
    token: String,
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
        token,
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

    async fn senden(
        &self,
        app: &axum::Router,
        pfad: &str,
        felder: &str,
    ) -> axum::response::Response {
        app.clone()
            .oneshot(
                Request::post(pfad)
                    .header(header::COOKIE, &self.cookies)
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .body(Body::from(format!(
                        "csrfmiddlewaretoken={}&{felder}",
                        self.token
                    )))
                    .unwrap(),
            )
            .await
            .unwrap()
    }

    async fn hochladen(
        &self,
        app: &axum::Router,
        dateiname: &str,
        inhalt: &[u8],
        mit_token: bool,
    ) -> axum::response::Response {
        let mut rumpf = Vec::new();
        if mit_token {
            rumpf.extend_from_slice(
                format!(
                    "--{GRENZE}\r\nContent-Disposition: form-data; name=\"csrfmiddlewaretoken\"\r\n\r\n{}\r\n",
                    self.token
                )
                .as_bytes(),
            );
        }
        rumpf.extend_from_slice(
            format!(
                "--{GRENZE}\r\nContent-Disposition: form-data; name=\"datei\"; filename=\"{dateiname}\"\r\nContent-Type: application/json\r\n\r\n"
            )
            .as_bytes(),
        );
        rumpf.extend_from_slice(inhalt);
        rumpf.extend_from_slice(format!("\r\n--{GRENZE}--\r\n").as_bytes());
        app.clone()
            .oneshot(
                Request::post("/lerninhalte/hochladen/")
                    .header(header::COOKIE, &self.cookies)
                    .header(
                        header::CONTENT_TYPE,
                        format!("multipart/form-data; boundary={GRENZE}"),
                    )
                    .body(Body::from(rumpf))
                    .unwrap(),
            )
            .await
            .unwrap()
    }
}

fn datei(karten: &str) -> Vec<u8> {
    format!(
        r#"{{"meta": {{"fach": "Englisch", "lehrwerk": "Green Line", "band": 1, "klasse": 5}},
           "inhalt": [{{"name": "Unit 1", "bloecke": [{{"name": "Vokabeln 1", "karten": {karten}}}]}}]}}"#
    )
    .into_bytes()
}

fn zwei_karten() -> Vec<u8> {
    datei(r#"[{"vorne": "house", "hinten": "Haus"}, {"vorne": "tree", "hinten": "Baum"}]"#)
}

async fn karten_im_block(s: &Speicher) -> Vec<String> {
    let Some(block) = s.lernbloecke().await.unwrap().into_iter().next() else {
        return Vec::new();
    };
    s.karten_des_blocks(block.block.id)
        .await
        .unwrap()
        .into_iter()
        .map(|k| k.begriff)
        .collect()
}

#[tokio::test]
async fn nur_mitarbeiter_erreichen_den_upload() {
    let a = aufbau();
    let r = a
        .app
        .clone()
        .oneshot(
            Request::get("/lerninhalte/hochladen/")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(r.status(), StatusCode::FOUND);
    assert!(ziel(&r).starts_with("/login/?next="), "{}", ziel(&r));
    let lena = anmelden(&a.app, "lena").await;
    for pfad in [
        "/lerninhalte/hochladen/",
        "/lerninhalte/vorschau/",
        "/lerninhalte/ergebnis/",
    ] {
        let r = lena.holen(&a.app, pfad).await;
        assert_eq!(
            (r.status(), ziel(&r)),
            (StatusCode::FOUND, "/".to_string()),
            "{pfad}"
        );
    }
    let r = lena.hochladen(&a.app, "a.json", &zwei_karten(), true).await;
    assert_eq!(ziel(&r), "/");
    assert!(a.speicher.lernbloecke().await.unwrap().is_empty());
    let mehr = text(lena.holen(&a.app, "/mehr/").await).await;
    assert!(!mehr.contains("/lerninhalte/hochladen/"));

    let chef = anmelden(&a.app, "chef").await;
    let seite = text(chef.holen(&a.app, "/lerninhalte/hochladen/").await).await;
    assert!(seite.contains(r#"type="file" id="datei" name="datei""#));
    assert!(seite.contains(r#"enctype="multipart/form-data""#));
    let mehr = text(chef.holen(&a.app, "/mehr/").await).await;
    assert!(mehr.contains("/lerninhalte/hochladen/"));
}

#[tokio::test]
async fn ohne_csrf_token_403() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    let r = chef
        .hochladen(&a.app, "a.json", &zwei_karten(), false)
        .await;
    assert_eq!(r.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn falsche_dateien_werden_abgewiesen_ohne_ihren_inhalt() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    let faelle: Vec<(&str, Vec<u8>, &str)> = vec![
        ("karten.csv", zwei_karten(), "Endung .json"),
        ("leer.json", Vec::new(), "Die Datei ist leer."),
        (
            "kaputt.json",
            br#"{"meta": geheim-1}"#.to_vec(),
            "kein gültiges JSON (Zeile 1",
        ),
        (
            "latin.json",
            b"{\"meta\": \"geheim-2 \xe4\"}".to_vec(),
            "nicht in UTF-8",
        ),
        (
            "ohne.json",
            datei(r#"[{"vorne": "geheim-3"}]"#),
            "Validierungsfehler: Unit 0, Block 0, Karte 0: Fehlendes &#39;hinten&#39; Feld",
        ),
        (
            "gross.json",
            vec![b' '; 2 * 1024 * 1024 + 1],
            "größer als 2 MB",
        ),
    ];
    for (name, inhalt, meldung) in faelle {
        let r = chef.hochladen(&a.app, name, &inhalt, true).await;
        assert_eq!(r.status(), StatusCode::OK, "{name}");
        let seite = text(r).await;
        assert!(seite.contains(meldung), "{name}: {seite}");
        assert!(!seite.contains("geheim-"), "{name} zeigt Inhalt");
    }
    assert!(a.speicher.lernbloecke().await.unwrap().is_empty());
}

#[tokio::test]
async fn hochladen_vorschau_einspielen_ergebnis() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    let r = chef
        .hochladen(&a.app, "../../etc/gl1.json", &zwei_karten(), true)
        .await;
    assert_eq!(
        (r.status(), ziel(&r)),
        (StatusCode::FOUND, "/lerninhalte/vorschau/".to_string())
    );
    assert!(
        a.speicher.lernbloecke().await.unwrap().is_empty(),
        "Vorschau schreibt nicht"
    );

    let seite = text(chef.holen(&a.app, "/lerninhalte/vorschau/").await).await;
    assert!(
        seite.contains("gl1.json") && !seite.contains("etc/"),
        "{seite}"
    );
    assert!(seite.contains("Green Line Band 1"));
    assert!(seite.contains(
        r#"<div class="fs-4 fw-bold">2</div><div class="small text-body-secondary">neu</div>"#
    ));
    assert!(!seite.contains("name=\"entfernen\""), "nichts zu entfernen");
    let token = feld_aus(&seite, "token");

    // Ein fremdes Token spielt nichts ein und lässt den Entwurf stehen.
    let r = chef
        .senden(&a.app, "/lerninhalte/einspielen/", "token=falsch")
        .await;
    assert_eq!(ziel(&r), "/lerninhalte/hochladen/");
    assert!(a.speicher.lernbloecke().await.unwrap().is_empty());

    let r = chef
        .senden(
            &a.app,
            "/lerninhalte/einspielen/",
            &format!("token={token}"),
        )
        .await;
    assert_eq!(ziel(&r), "/lerninhalte/ergebnis/");
    assert_eq!(karten_im_block(&a.speicher).await, vec!["house", "tree"]);
    let seite = text(chef.holen(&a.app, "/lerninhalte/ergebnis/").await).await;
    assert!(
        seite.contains(
            "Erfolgreich eingespielt: 1 Blöcke, 2 Karten (2 neu, 0 geändert, 0 entfernt)"
        ),
        "{seite}"
    );
    assert!(seite.contains("href=\"/buecher/"));

    // Derselbe Token ein zweites Mal: verbraucht.
    let r = chef
        .senden(
            &a.app,
            "/lerninhalte/einspielen/",
            &format!("token={token}"),
        )
        .await;
    assert_eq!(ziel(&r), "/lerninhalte/hochladen/");

    let r = chef.holen(&a.app, "/lerninhalte/einspielen/").await;
    assert_eq!(r.status(), StatusCode::METHOD_NOT_ALLOWED);
}

#[tokio::test]
async fn fehlende_karten_nur_mit_bestaetigung_entfernen() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    chef.hochladen(&a.app, "v1.json", &zwei_karten(), true)
        .await;
    let seite = text(chef.holen(&a.app, "/lerninhalte/vorschau/").await).await;
    chef.senden(
        &a.app,
        "/lerninhalte/einspielen/",
        &format!("token={}", feld_aus(&seite, "token")),
    )
    .await;
    // Lernstand an „tree“, dann eine Datei ohne „tree“.
    let block = a.speicher.lernbloecke().await.unwrap()[0].block.id;
    let tree = a.speicher.karten_des_blocks(block).await.unwrap()[1].id;
    let lena = karteikarten_domain::id::BenutzerId::from_trusted(2);
    let mut stand = a
        .speicher
        .kartenstaende_sichern(
            lena,
            &[tree],
            NaiveDate::from_ymd_opt(2026, 12, 24).unwrap(),
        )
        .await
        .unwrap();
    stand[0].stufe = Stufe::parse(3).unwrap();
    a.speicher.kartenstaende_speichern(&stand).await.unwrap();

    let ohne_tree = datei(r#"[{"vorne": "house", "hinten": "Haus"}]"#);
    chef.hochladen(&a.app, "v2.json", &ohne_tree, true).await;
    let seite = text(chef.holen(&a.app, "/lerninhalte/vorschau/").await).await;
    assert!(seite.contains("1 Karten fehlen in der Datei"), "{seite}");
    assert!(
        seite.contains("1 Lernst&auml;nde") || seite.contains("1 Lernstände"),
        "{seite}"
    );
    assert!(seite.contains(r#"name="bestaetigt" required"#));
    let token = feld_aus(&seite, "token");

    // Entfernen ohne Häkchen: nichts eingespielt, Entwurf bleibt.
    let r = chef
        .senden(
            &a.app,
            "/lerninhalte/einspielen/",
            &format!("token={token}&entfernen=ja"),
        )
        .await;
    assert_eq!(ziel(&r), "/lerninhalte/vorschau/");
    assert_eq!(karten_im_block(&a.speicher).await, vec!["house", "tree"]);
    let seite = text(chef.holen(&a.app, "/lerninhalte/vorschau/").await).await;
    assert!(seite.contains("Zum Entfernen bitte bestätigen"), "{seite}");

    // Mit Häkchen: „tree“ samt Lernstand weg.
    let r = chef
        .senden(
            &a.app,
            "/lerninhalte/einspielen/",
            &format!("token={token}&entfernen=ja&bestaetigt=on"),
        )
        .await;
    assert_eq!(ziel(&r), "/lerninhalte/ergebnis/");
    assert_eq!(karten_im_block(&a.speicher).await, vec!["house"]);
    assert!(
        a.speicher
            .kartenstaende(lena, &[tree])
            .await
            .unwrap()
            .is_empty()
    );
    let seite = text(chef.holen(&a.app, "/lerninhalte/ergebnis/").await).await;
    assert!(
        seite.contains("1 Karten, die in der Datei fehlten, wurden entfernt."),
        "{seite}"
    );
}

#[tokio::test]
async fn ohne_entwurf_zurueck_zum_formular() {
    let a = aufbau();
    let chef = anmelden(&a.app, "chef").await;
    let r = chef.holen(&a.app, "/lerninhalte/vorschau/").await;
    assert_eq!(ziel(&r), "/lerninhalte/hochladen/");
    let seite = text(chef.holen(&a.app, "/lerninhalte/hochladen/").await).await;
    assert!(seite.contains("Keine Vorschau vorhanden"));
    let r = chef.holen(&a.app, "/lerninhalte/ergebnis/").await;
    assert_eq!(ziel(&r), "/lerninhalte/hochladen/");
}
