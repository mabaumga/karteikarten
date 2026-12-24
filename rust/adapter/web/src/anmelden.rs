//! Anmelden, Abmelden und Kennwortwechsel wie Djangos `LoginView`, `LogoutView` und
//! `passwort_aendern` (ADR 0002). Die Kennwortprüfung rechnet `chassis-zugang` gegen den
//! gespeicherten `pbkdf2_sha256`-Hash; neue Kennwörter bekommen dasselbe Format.

use std::net::SocketAddr;

use askama::Template;
use axum::extract::{ConnectInfo, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::response::Response;
use chassis_zugang::Schluessel;
use chassis_zugang::adresse::client_adresse;
use chassis_zugang::kennwort;
use karteikarten_domain::anwendung::zugang::kennwortwechsel_pruefen;
use karteikarten_domain::ports::{Bestaende, Umwelt};

use crate::rahmen::{Rahmen, Seite, Sitzungsdaten, umleiten};
use crate::schutz::{salz, urlencoded, zufall};
use crate::seiten;
use crate::{Angemeldet, CSRF_FELD, Felder, SITZUNG_COOKIE, Zustand};

/// Gegen diesen Wert wird bei unbekanntem Konto geprüft: gleiche Rechenzeit, passt nie.
const ATTRAPPE_HASH: &str =
    "pbkdf2_sha256$1500000$attrappe$AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";

/// Text der Django-Vorlage bei `form.errors`.
const UNGUELTIG: &str = "Benutzername oder Passwort falsch.";
const GESPERRT: &str = "Zu viele Fehlversuche. Bitte in 30 Minuten erneut versuchen.";

#[derive(Template)]
#[template(path = "anmelden.html")]
struct AnmeldenT<'a> {
    r: Rahmen,
    csrf_feld: &'a str,
    fehler: &'a str,
}

#[derive(Template)]
#[template(path = "passwort_aendern.html")]
struct PasswortT<'a> {
    r: Rahmen,
    csrf_feld: &'a str,
    pflicht: bool,
    fehler: &'a [&'static str],
}

async fn anmeldeseite<B: Bestaende, U: Umwelt>(
    z: &Zustand<B, U>,
    kopf: &HeaderMap,
    status: StatusCode,
    fehler: &str,
) -> Response {
    Seite::ohne_konto(z, kopf)
        .status(status)
        .zeigen(|r| {
            AnmeldenT {
                r,
                csrf_feld: CSRF_FELD,
                fehler,
            }
            .render()
        })
        .await
}

/// Nur Pfade der eigenen Seite sind als Ziel erlaubt (`url_has_allowed_host_and_scheme`).
fn sicheres_ziel(ziel: &str) -> bool {
    ziel.starts_with('/') && !ziel.starts_with("//") && !ziel.contains('\\')
}

fn felder(anfrage: &Request) -> Felder {
    anfrage
        .extensions()
        .get::<Felder>()
        .cloned()
        .unwrap_or_default()
}

/// `GET /login/` zeigt das Formular (auch Angemeldeten), `POST` meldet an.
pub async fn anmelden<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    match *anfrage.method() {
        Method::GET | Method::HEAD => {
            return anmeldeseite(&z, anfrage.headers(), StatusCode::OK, "").await;
        }
        Method::POST => {}
        _ => return seiten::nur_post(),
    }
    let f = felder(&anfrage);
    let name = f.wert("username").trim().to_string();
    let abfrage = Felder(urlencoded(anfrage.uri().query().unwrap_or("").as_bytes()));
    let weiter = Some(f.wert("next"))
        .filter(|w| !w.is_empty())
        .unwrap_or_else(|| abfrage.wert("next"))
        .to_string();
    let gegenstelle = anfrage
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map_or_else(|| "-".to_string(), |c| c.0.ip().to_string());
    let weitergeleitet = anfrage
        .headers()
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok());
    let schluessel = Schluessel::neu(
        client_adresse(z.einstellungen.hinter_proxy, weitergeleitet, &gegenstelle),
        &name,
    );
    if z.sperre.gesperrt(&schluessel) {
        return anmeldeseite(
            &z,
            anfrage.headers(),
            StatusCode::TOO_MANY_REQUESTS,
            GESPERRT,
        )
        .await;
    }
    let konto = match z.anwendung.anmeldekonto(&name).await {
        Ok(k) => k,
        Err(e) => return seiten::fehler_500(&e),
    };
    // Auch ohne Konto rechnen: gleiche Dauer, kein Hinweis, ob es den Namen gibt.
    let hash = konto
        .as_ref()
        .map_or(ATTRAPPE_HASH, |k| k.kennwort_hash.as_str());
    let stimmt = kennwort::passt(f.wert("password"), hash);
    let Some(konto) = konto.filter(|_| stimmt) else {
        z.sperre.fehlversuch(&schluessel);
        if z.sperre.gesperrt(&schluessel) {
            return anmeldeseite(
                &z,
                anfrage.headers(),
                StatusCode::TOO_MANY_REQUESTS,
                GESPERRT,
            )
            .await;
        }
        return anmeldeseite(&z, anfrage.headers(), StatusCode::OK, UNGUELTIG).await;
    };
    z.sperre.erfolg(&schluessel);
    let Some(token) = zufall().map(chassis_sitzung::neues_token) else {
        return seiten::fehler_500(&karteikarten_domain::ports::Fehler("kein Zufall".into()));
    };
    let dauer = i64::try_from(z.einstellungen.sitzung_sekunden).unwrap_or(i64::MAX);
    let ablauf = z.anwendung.jetzt() + chrono::TimeDelta::seconds(dauer);
    if let Err(e) = z
        .anwendung
        .sitzung_eroeffnen(konto.id, &chassis_sitzung::token_hash(&token), ablauf)
        .await
    {
        return seiten::fehler_500(&e);
    }
    let ziel = if sicheres_ziel(&weiter) {
        weiter
    } else {
        "/".to_string()
    };
    let mut r = seiten::umleitung(&ziel);
    // Wie Djangos `login()` (`rotate_token`): neues CSRF-Geheimnis nach der Anmeldung. Reihenfolge
    // wie Django: erst `csrftoken`, dann `sessionid`.
    if let Ok(w) = HeaderValue::from_str(&seiten::csrf_cookie_neu(&z)) {
        r.headers_mut().append(header::SET_COOKIE, w);
    }
    let zeile = chassis_sitzung::cookie::setzen(
        SITZUNG_COOKIE,
        &token,
        z.einstellungen.sitzung_sekunden,
        z.einstellungen.hinter_proxy,
    );
    if let Ok(w) = HeaderValue::from_str(&zeile) {
        r.headers_mut().append(header::SET_COOKIE, w);
    }
    r
}

/// `POST /logout/` beendet die Sitzung und führt zur Anmeldung; GET ist 405 wie `LogoutView`.
pub async fn abmelden<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    if let Some(a) = anfrage.extensions().get::<Angemeldet>()
        && let Err(e) = z.anwendung.abmelden(&a.token_hash).await
    {
        return seiten::fehler_500(&e);
    }
    let mut r = seiten::umleitung("/login/");
    let zeile = chassis_sitzung::cookie::loeschen(SITZUNG_COOKIE, z.einstellungen.hinter_proxy);
    if let Ok(w) = HeaderValue::from_str(&zeile) {
        r.headers_mut().append(header::SET_COOKIE, w);
    }
    r
}

/// `/passwort-aendern/`: Formular und Wechsel; bei Pflicht mit Hinweis.
pub async fn passwort_aendern<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let Some(a) = anfrage.extensions().get::<Angemeldet>().cloned() else {
        return seiten::zur_anmeldung(&voller_pfad(&anfrage));
    };
    let pflicht = a.konto.muss_passwort_aendern;
    let mut fehler: Vec<&'static str> = Vec::new();
    if anfrage.method() == Method::POST {
        let f = felder(&anfrage);
        let (aktuell, neu, bestaetigung) = (
            f.wert("current_password"),
            f.wert("new_password"),
            f.wert("confirm_password"),
        );
        let gespeichert = match z.anwendung.kennwort_hash(a.konto.benutzer.id).await {
            Ok(h) => h.unwrap_or_default(),
            Err(e) => return seiten::fehler_500(&e),
        };
        let stimmt = kennwort::passt(aktuell, &gespeichert);
        fehler = kennwortwechsel_pruefen(stimmt, aktuell, neu, bestaetigung);
        if fehler.is_empty() {
            let Some(s) = salz() else {
                return seiten::fehler_500(&karteikarten_domain::ports::Fehler(
                    "kein Zufall".into(),
                ));
            };
            let hash = kennwort::hashen(neu, &s, z.einstellungen.kennwort_runden);
            if let Err(e) = z
                .anwendung
                .kennwort_speichern(a.konto.benutzer.id, &hash, &a.token_hash)
                .await
            {
                return seiten::fehler_500(&e);
            }
            let mut daten = Sitzungsdaten::von(&a);
            daten.melden("success", "Passwort wurde erfolgreich geaendert.");
            return umleiten(&z, &a, &mut daten, "/").await;
        }
    }
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_meldungen()
        .zeigen(|r| {
            PasswortT {
                r,
                csrf_feld: CSRF_FELD,
                pflicht,
                fehler: &fehler,
            }
            .render()
        })
        .await
}

/// Pfad samt Abfrage, wie `request.get_full_path()`.
pub fn voller_pfad(anfrage: &Request) -> String {
    anfrage.uri().path_and_query().map_or_else(
        || anfrage.uri().path().to_string(),
        |p| p.as_str().to_string(),
    )
}
