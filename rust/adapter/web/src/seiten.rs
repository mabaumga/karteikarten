//! Rahmen der Antworten: HTML mit CSRF-Cookie, Umleitungen, Fehlseiten (404, 403, 405, 500).

use askama::Template;
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use karteikarten_domain::ports::Fehler;

use crate::rahmen::Rahmen;
use crate::schutz::{cookie_wert, zufall};
use crate::{CSRF_COOKIE, Zustand};

/// Inhaltstyp jeder HTML-Antwort, wörtlich wie Django.
pub const HTML: &str = "text/html; charset=utf-8";
/// Lebensdauer des CSRF-Cookies wie Django (`CSRF_COOKIE_AGE`, ein Jahr in Wochen).
const CSRF_ALTER: u64 = 31_449_600;

#[derive(Template)]
#[template(path = "fehler.html")]
struct FehlerT<'a> {
    r: Rahmen,
    titel: &'a str,
    text: &'a str,
}

fn fehlerseite(status: StatusCode, titel: &str, text: &str) -> Response {
    let koerper = FehlerT {
        r: Rahmen::leer(),
        titel,
        text,
    }
    .render()
    .unwrap_or_default();
    (status, [(header::CONTENT_TYPE, HTML)], koerper).into_response()
}

pub fn nicht_gefunden() -> Response {
    fehlerseite(
        StatusCode::NOT_FOUND,
        "Nicht gefunden",
        "Die angeforderte Seite gibt es nicht.",
    )
}

pub fn csrf_abgelehnt() -> Response {
    fehlerseite(
        StatusCode::FORBIDDEN,
        "Verboten (403)",
        "CSRF-Prüfung fehlgeschlagen. Anfrage abgebrochen.",
    )
}

pub fn fehler_400() -> Response {
    fehlerseite(
        StatusCode::BAD_REQUEST,
        "Ungültige Anfrage",
        "Die Anfrage war ungültig.",
    )
}

/// 405 wie `require_POST`: nur POST erlaubt.
pub fn nur_post() -> Response {
    let mut r = fehlerseite(
        StatusCode::METHOD_NOT_ALLOWED,
        "Methode nicht erlaubt",
        "Diese Adresse nimmt nur POST an.",
    );
    r.headers_mut()
        .insert(header::ALLOW, HeaderValue::from_static("POST"));
    r
}

pub fn fehler_500(e: &Fehler) -> Response {
    crate::protokoll::fehler("web", &format!("Fehler: {e}"));
    fehlerseite(
        StatusCode::INTERNAL_SERVER_ERROR,
        "Serverfehler",
        "Ein interner Fehler ist aufgetreten.",
    )
}

pub fn umleitung(ziel: &str) -> Response {
    let mut r = StatusCode::FOUND.into_response();
    if let Ok(w) = HeaderValue::from_str(ziel) {
        r.headers_mut().insert(header::LOCATION, w);
    }
    r
}

/// Prozentkodierung wie Pythons `quote(..., safe="/")`.
fn kodieren(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' | b'/' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Zur Anmeldung wie `login_required`: `/login/?next=<voller Pfad>`.
pub fn zur_anmeldung(voller_pfad: &str) -> Response {
    umleitung(&format!("/login/?next={}", kodieren(voller_pfad)))
}

/// Der Wert des CSRF-Cookies und die `Set-Cookie`-Zeile dazu. Wie Django wird das Cookie bei
/// jeder Seite mit Formular (neu) gesetzt, damit seine Laufzeit von vorn beginnt.
pub fn csrf_cookie<B, U>(z: &Zustand<B, U>, kopf: &HeaderMap) -> (String, String) {
    let wert = cookie_wert(kopf, CSRF_COOKIE)
        .unwrap_or_else(|| zufall().map(chassis_csrf::geheimnis).unwrap_or_default());
    let sicher = if z.einstellungen.hinter_proxy {
        "; Secure"
    } else {
        ""
    };
    let zeile = format!("{CSRF_COOKIE}={wert}; Max-Age={CSRF_ALTER}; Path=/; SameSite=Lax{sicher}");
    (wert, zeile)
}

/// Ein **neues** CSRF-Geheimnis als `Set-Cookie`-Zeile, wie Djangos `rotate_token` bei der
/// Anmeldung: Ein vor der Anmeldung gesehenes Token gilt danach nicht mehr.
pub fn csrf_cookie_neu<B, U>(z: &Zustand<B, U>) -> String {
    let wert = zufall().map(chassis_csrf::geheimnis).unwrap_or_default();
    let sicher = if z.einstellungen.hinter_proxy {
        "; Secure"
    } else {
        ""
    };
    format!("{CSRF_COOKIE}={wert}; Max-Age={CSRF_ALTER}; Path=/; SameSite=Lax{sicher}")
}

/// Eine HTML-Seite mit Formular: rendert mit dem Token und setzt das CSRF-Cookie.
pub fn html_mit_token<B, U>(
    z: &Zustand<B, U>,
    kopf: &HeaderMap,
    status: StatusCode,
    rendern: impl FnOnce(&str) -> Result<String, askama::Error>,
) -> Response {
    let (cookie, zeile) = csrf_cookie(z, kopf);
    let token = z.csrf.token(&cookie);
    let koerper = match rendern(&token) {
        Ok(k) => k,
        Err(e) => return fehler_500(&Fehler(format!("Vorlage: {e}"))),
    };
    let mut r = (status, [(header::CONTENT_TYPE, HTML)], koerper).into_response();
    if let Ok(w) = HeaderValue::from_str(&zeile) {
        r.headers_mut().append(header::SET_COOKIE, w);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_wie_django() {
        assert_eq!(kodieren("/tests/1/"), "/tests/1/");
        assert_eq!(kodieren("/x/?a=1&b=ä"), "/x/%3Fa%3D1%26b%3D%C3%A4");
    }
}
