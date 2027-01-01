//! Web-Adapter der Rust-Fassung (Welle 3, KK-34): Rahmen, `/health/`, Fehlseiten,
//! Sicherheits-Header, Anmeldung mit Sitzung in `rs_sitzung`, Login-Sperre, Kennwortwechsel mit
//! Pflicht-Weiche, CSRF wie Django und Seitenhüllen aller Routen mit den Statuscodes aus
//! `features/http/rollen.feature`.
//!
//! - **Django gilt.** Reihenfolge der Prüfungen wie dort: Adresse auflösen (sonst 404), Pflicht zum
//!   Kennwortwechsel (Middleware), CSRF (vor jeder Ansicht), dann in der Ansicht Anmeldung,
//!   Mitarbeiterrolle, Methode (405) und zuletzt das Objekt (404).
//! - **Nur die Fassade.** Handler kennen [`Anwendung`], nie einen Port.
//! - Dienstfreie Teile (Cookies, CSRF, Kennwort, Sperre, Header) kommen aus den Chassis-Crates;
//!   der Anschluss steht in [`schutz`].
//! - Bewusste Abweichungen (ADR 0002, Frage 3): CSP `script-src 'self'`, hinter dem Proxy `Secure`
//!   an beiden Cookies, Login-Sperre. Den Django-Admin gibt es nicht.

/// `Result<T, Response>` auspacken, sonst die Antwort zurückgeben (Prüfungen am Handler-Anfang).
macro_rules! oder_antwort {
    ($e:expr) => {
        match $e {
            Ok(wert) => wert,
            Err(antwort) => return antwort,
        }
    };
}

/// Ein Anwendungsfall-Future abwarten; ein Fehler wird zur Seite 500.
macro_rules! oder_500 {
    ($e:expr) => {
        match $e.await {
            Ok(wert) => wert,
            Err(fehler) => return seiten::fehler_500(&fehler),
        }
    };
}

mod abgleich;
mod anmelden;
mod ansicht;
#[allow(dead_code)] // Teile nutzen erst die Pakete 5b bis 5e.
mod format;
mod gesundheit;
mod hochladen;
mod huellen;
mod konten;
mod lernen;
pub mod protokoll;
mod pwa;
#[allow(dead_code)] // Teile nutzen erst die Pakete 5b bis 5e.
mod rahmen;
mod schutz;
mod seiten;
mod startseite;
mod system;
mod uebungssets;
mod verwaltung;

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use axum::Router;
use axum::extract::{MatchedPath, Request, State};
use axum::http::{HeaderName, HeaderValue};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{MethodRouter, any};
use chassis_zugang::Regel;
use karteikarten_domain::anwendung::fassade::Anwendung;
use karteikarten_domain::ports::{Bestaende, Sitzungskonto, Umwelt};

use schutz::{Csrf, Sperre, cookie_wert, zufall};

/// Cookie der Sitzung (Entscheidung E5: wie Django `sessionid`).
pub const SITZUNG_COOKIE: &str = "sessionid";
/// Cookie des CSRF-Geheimnisses, wie Django; das JavaScript der PWA liest es.
pub const CSRF_COOKIE: &str = "csrftoken";
/// Formularfeld und Kopfzeile des CSRF-Tokens, wie Django.
pub const CSRF_FELD: &str = "csrfmiddlewaretoken";
const CSRF_KOPF: &str = "x-csrftoken";

/// Prüfung der Datenbank für `/health/`; die Verdrahtung (`app`) liefert sie.
pub type Pruefung =
    Arc<dyn Fn() -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send + Sync>;

/// Was der Adapter von außen braucht.
#[derive(Clone)]
pub struct Einstellungen {
    /// Hinter einem Proxy mit TLS: `Secure` an den Cookies, Adresse aus `X-Forwarded-For`.
    pub hinter_proxy: bool,
    /// Geheimnis für die Ableitung des CSRF-Geheimnisses; leer: zufällig je Start (E6).
    pub geheimnis: Vec<u8>,
    /// Runden für neue Kennwort-Hashes (Django 6.1: 1.500.000).
    pub kennwort_runden: u32,
    /// Lebensdauer einer Sitzung in Sekunden (Django: zwei Wochen).
    pub sitzung_sekunden: u64,
    /// Version für `/health/`.
    pub version: String,
    /// Prüfung der Datenbank für `/health/`.
    pub datenbank: Pruefung,
    /// Verzeichnis der Sicherungsdateien (Paket 5e, `KK_SICHERUNG`).
    pub sicherung: std::path::PathBuf,
    /// Kurzer Commit des Builds für die Systemübersicht (`KK_GIT_SHA`, im Image gesetzt).
    pub commit: String,
    /// Bauzeit für die Systemübersicht (`KK_BUILD_TIMESTAMP`, im Image gesetzt).
    pub gebaut: String,
    /// Bearer-Token für `/system/status.json` (`HEALTH_DEEP_TOKEN`); `None`: der Endpunkt bleibt zu.
    pub tiefen_token: Option<String>,
}

impl Einstellungen {
    pub fn neu(version: &str, datenbank: Pruefung) -> Self {
        Self {
            hinter_proxy: true,
            geheimnis: Vec::new(),
            kennwort_runden: 1_500_000,
            sitzung_sekunden: 1_209_600,
            version: version.to_string(),
            datenbank,
            sicherung: std::path::PathBuf::from("data/backup"),
            commit: String::new(),
            gebaut: String::new(),
            tiefen_token: None,
        }
    }
}

pub(crate) struct Zustand<B, U> {
    pub(crate) anwendung: Anwendung<B, U>,
    pub(crate) einstellungen: Arc<Einstellungen>,
    pub(crate) csrf: Arc<Csrf>,
    pub(crate) sperre: Arc<Sperre>,
    /// Entwürfe des JSON-Uploads je Konto (Paket 5f, Entscheidung E10).
    pub(crate) entwuerfe: Arc<hochladen::Entwuerfe>,
}

impl<B, U> Clone for Zustand<B, U> {
    fn clone(&self) -> Self {
        Self {
            anwendung: self.anwendung.clone(),
            einstellungen: Arc::clone(&self.einstellungen),
            csrf: Arc::clone(&self.csrf),
            sperre: Arc::clone(&self.sperre),
            entwuerfe: Arc::clone(&self.entwuerfe),
        }
    }
}

/// Das Konto der Sitzung samt Hash des Tokens, als Erweiterung der Anfrage.
#[derive(Clone)]
pub(crate) struct Angemeldet {
    pub(crate) konto: Sitzungskonto,
    pub(crate) token_hash: String,
}

/// Die Felder eines Formulars, einmal gelesen (in der CSRF-Prüfung) und an die Anfrage gehängt.
#[derive(Clone, Default)]
pub(crate) struct Felder(pub(crate) Vec<(String, String)>);

impl Felder {
    pub(crate) fn wert(&self, name: &str) -> &str {
        self.0
            .iter()
            .find(|(k, _)| k == name)
            .map_or("", |(_, w)| w.as_str())
    }

    /// Alle Werte eines Feldes (`request.POST.getlist`).
    pub(crate) fn alle(&self, name: &str) -> Vec<&str> {
        self.0
            .iter()
            .filter(|(k, _)| k == name)
            .map(|(_, w)| w.as_str())
            .collect()
    }

    /// Ist das Feld überhaupt da (`name in request.POST`)?
    #[allow(dead_code)] // für die Pakete 5b bis 5e
    pub(crate) fn hat(&self, name: &str) -> bool {
        self.0.iter().any(|(k, _)| k == name)
    }
}

/// Hochgeladene Dateien eines Formulars (`request.FILES`): Feldname, Dateiname, Inhalt.
#[derive(Clone, Default)]
pub(crate) struct Dateien(pub(crate) Vec<(String, String, Vec<u8>)>);

impl Dateien {
    /// Die Datei eines Feldes (`request.FILES.get`); eine leere Auswahl zählt nicht.
    pub(crate) fn datei(&self, feld: &str) -> Option<&[u8]> {
        self.0
            .iter()
            .find(|(f, name, _)| f == feld && !name.is_empty())
            .map(|(_, _, inhalt)| inhalt.as_slice())
    }

    /// Wie [`Dateien::datei`], mit dem Dateinamen, wie der Browser ihn schickt (ungeprüft).
    pub(crate) fn datei_mit_namen(&self, feld: &str) -> Option<(&str, &[u8])> {
        self.0
            .iter()
            .find(|(f, name, _)| f == feld && !name.is_empty())
            .map(|(_, name, inhalt)| (name.as_str(), inhalt.as_slice()))
    }
}

/// Routen mit eigenem Handler: Muster wie in [`huellen::HUELLEN`] und der Handler (`any`, die
/// Methode prüft der Handler selbst in Djangos Reihenfolge). Je Paket der Welle 5 ein Modul.
pub(crate) type Routen<B, U> = Vec<(&'static str, MethodRouter<Zustand<B, U>>)>;

fn eigene_routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    let mut r = Vec::new();
    r.extend(startseite::routen::<B, U>());
    r.extend(lernen::routen::<B, U>());
    r.extend(uebungssets::routen::<B, U>());
    r.extend(verwaltung::routen::<B, U>());
    r.extend(konten::routen::<B, U>());
    r.extend(hochladen::routen::<B, U>());
    r
}

/// Adressen, die bei Pflicht zum Kennwortwechsel offen bleiben (`ALLOWED_URLS` der Middleware).
const OHNE_PFLICHT: [&str; 5] = [
    "/passwort-aendern/",
    "/logout/",
    "/login/",
    "/manifest.json",
    "/sw.js",
];

/// Ein Platzhalter des Musters ist eine Nummer (`<int:pk>`), außer `modus` und `datei` (`<str:…>`).
fn ist_nummer(platzhalter: &str) -> bool {
    !matches!(platzhalter, "modus" | "datei")
}

/// Passt der Pfad wie bei Django? Nummern-Platzhalter nur aus Ziffern, sonst ist es 404.
pub(crate) fn pfad_gilt(muster: &str, pfad: &str) -> bool {
    let teile: Vec<&str> = pfad.split('/').collect();
    let vorlage: Vec<&str> = muster.split('/').collect();
    teile.len() == vorlage.len()
        && vorlage.iter().zip(&teile).all(|(v, t)| {
            match v.strip_prefix('{').and_then(|r| r.strip_suffix('}')) {
                Some(name) if ist_nummer(name) => {
                    !t.is_empty() && t.chars().all(|z| z.is_ascii_digit())
                }
                _ => true,
            }
        })
}

fn muster(anfrage: &Request) -> String {
    anfrage
        .extensions()
        .get::<MatchedPath>()
        .map(|m| m.as_str().to_string())
        .unwrap_or_default()
}

/// Wie Djangos URL-Auflösung: `<int:pk>` mit Text ist 404, vor allem anderen.
async fn aufloesen(anfrage: Request, weiter: Next) -> Response {
    if !pfad_gilt(&muster(&anfrage), anfrage.uri().path()) {
        return seiten::nicht_gefunden();
    }
    weiter.run(anfrage).await
}

/// Liest die Sitzung aus dem Cookie und hängt das Konto an die Anfrage (`AuthenticationMiddleware`).
async fn sitzung<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    mut anfrage: Request,
    weiter: Next,
) -> Response {
    if let Some(token) = cookie_wert(anfrage.headers(), SITZUNG_COOKIE) {
        let hash = chassis_sitzung::token_hash(&token);
        match z.anwendung.angemeldet(&hash).await {
            Ok(Some(konto)) => {
                anfrage.extensions_mut().insert(Angemeldet {
                    konto,
                    token_hash: hash,
                });
            }
            Ok(None) => {}
            Err(e) => return seiten::fehler_500(&e),
        }
    }
    weiter.run(anfrage).await
}

/// Pflicht zum Kennwortwechsel (`PasswordChangeRequiredMiddleware` nach KK-20): jede bekannte
/// Adresse außer den freien führt auf den Wechsel, auch POST und `/health/`.
async fn pflicht(anfrage: Request, weiter: Next) -> Response {
    let muss = anfrage
        .extensions()
        .get::<Angemeldet>()
        .is_some_and(|a| a.konto.muss_passwort_aendern);
    if muss && !OHNE_PFLICHT.contains(&muster(&anfrage).as_str()) {
        return seiten::umleitung("/passwort-aendern/");
    }
    weiter.run(anfrage).await
}

/// CSRF wie `CsrfViewMiddleware`: jede nicht sichere Methode braucht Cookie und passendes Token
/// (Formularfeld, sonst Kopfzeile) und, falls genannt, die eigene Herkunft.
async fn csrf<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
    weiter: Next,
) -> Response {
    let (teile, koerper) = anfrage.into_parts();
    let Ok(roh) = axum::body::to_bytes(koerper, 32 * 1024 * 1024).await else {
        return seiten::fehler_400();
    };
    let felder = Felder(schutz::formularfelder(&teile.headers, &roh));
    let dateien = Dateien(schutz::formulardateien(&teile.headers, &roh));
    let sicher = matches!(teile.method.as_str(), "GET" | "HEAD" | "OPTIONS" | "TRACE");
    if !sicher {
        let kopf = |n: &str| teile.headers.get(n).and_then(|v| v.to_str().ok());
        let token = Some(felder.wert(CSRF_FELD))
            .filter(|t| !t.is_empty())
            .or_else(|| kopf(CSRF_KOPF))
            .unwrap_or("");
        let cookie = cookie_wert(&teile.headers, CSRF_COOKIE).unwrap_or_default();
        let herkunft = chassis_csrf::herkunft_passt(
            kopf("origin"),
            kopf("referer"),
            kopf("host").unwrap_or(""),
        );
        if !(z.csrf.stimmt(&cookie, token) && herkunft) {
            return seiten::csrf_abgelehnt();
        }
    }
    let mut anfrage = Request::from_parts(teile, axum::body::Body::from(roh));
    anfrage.extensions_mut().insert(felder);
    anfrage.extensions_mut().insert(dateien);
    weiter.run(anfrage).await
}

/// Die Sicherheits-Header auf jeder Antwort: die aus `chassis-web` (mit CSP) und
/// `Cross-Origin-Opener-Policy` wie Django.
async fn sicherheitsheader(anfrage: Request, weiter: Next) -> Response {
    let mut antwort = weiter.run(anfrage).await;
    let kopf = antwort.headers_mut();
    for (name, wert) in chassis_web::sicherheitsheader() {
        kopf.insert(
            HeaderName::from_static(name),
            HeaderValue::from_static(wert),
        );
    }
    kopf.insert(
        HeaderName::from_static("cross-origin-opener-policy"),
        HeaderValue::from_static("same-origin"),
    );
    antwort
}

/// Routen mit festem Handler im Router (ohne Platzhalter), für [`schraegstrich`].
const FESTE_ROUTEN: [&str; 12] = [
    "/health/",
    "/login/",
    "/logout/",
    "/passwort-aendern/",
    "/manifest.json",
    "/sw.js",
    "/js/db.js",
    "/js/sync.js",
    "/js/offline-learning.js",
    "/api/karte/{karte}/antwort/",
    "/api/sync/pull/",
    "/api/sync/push/",
];

/// Wie Djangos `APPEND_SLASH` (`CommonMiddleware`): Gibt es die Adresse nicht, wohl aber mit
/// Schrägstrich am Ende, antwortet der Dienst mit 301 dorthin (samt Abfrage); sonst 404.
async fn schraegstrich(alle: Arc<Vec<&'static str>>, anfrage: Request) -> Response {
    let pfad = anfrage.uri().path();
    if !pfad.ends_with('/') {
        let mit = format!("{pfad}/");
        if alle.iter().any(|m| pfad_gilt(m, &mit)) {
            let ziel = match anfrage.uri().query() {
                Some(q) => format!("{mit}?{q}"),
                None => mit,
            };
            let mut r = axum::http::StatusCode::MOVED_PERMANENTLY.into_response();
            if let Ok(w) = HeaderValue::from_str(&ziel) {
                r.headers_mut().insert(axum::http::header::LOCATION, w);
            }
            return r;
        }
    }
    seiten::nicht_gefunden()
}

/// Der Router aller Routen.
pub fn router<B: Bestaende, U: Umwelt>(
    anwendung: Anwendung<B, U>,
    einstellungen: Einstellungen,
) -> Router {
    let geheimnis = if einstellungen.geheimnis.is_empty() {
        zufall().map(|z| z.to_vec()).unwrap_or_default()
    } else {
        einstellungen.geheimnis.clone()
    };
    let z = Zustand {
        anwendung,
        einstellungen: Arc::new(einstellungen),
        csrf: Arc::new(Csrf::neu(geheimnis)),
        sperre: Arc::new(Sperre::neu(Regel::STANDARD)),
        entwuerfe: Arc::new(hochladen::Entwuerfe::default()),
    };
    let mut r: Router<Zustand<B, U>> = Router::new()
        .route("/health/", any(gesundheit::health::<B, U>))
        .route("/login/", any(anmelden::anmelden::<B, U>))
        .route("/logout/", any(anmelden::abmelden::<B, U>))
        .route(
            "/passwort-aendern/",
            any(anmelden::passwort_aendern::<B, U>),
        )
        .route("/manifest.json", any(pwa::manifest))
        .route("/sw.js", any(pwa::service_worker))
        .route("/js/db.js", any(pwa::db))
        .route("/js/sync.js", any(pwa::sync))
        .route("/js/offline-learning.js", any(pwa::offline_lernen))
        .route(
            "/api/karte/{karte}/antwort/",
            any(abgleich::karte_antwort::<B, U>),
        )
        .route("/api/sync/pull/", any(abgleich::sync_pull::<B, U>))
        .route("/api/sync/push/", any(abgleich::sync_push::<B, U>))
        .nest(system::BASIS, system::router(&z))
        .route("/system/", any(system::mit_schraegstrich));
    let eigene = eigene_routen::<B, U>();
    let belegt: Vec<&str> = eigene.iter().map(|(m, _)| *m).collect();
    let mut alle: Vec<&'static str> = FESTE_ROUTEN.to_vec();
    alle.extend(eigene.iter().map(|(m, _)| *m));
    alle.extend(huellen::HUELLEN.iter().map(|h| h.muster));
    let alle = Arc::new(alle);
    for (muster, handler) in eigene {
        r = r.route(muster, handler);
    }
    for h in huellen::HUELLEN
        .iter()
        .filter(|h| !belegt.contains(&h.muster))
    {
        r = r.route(
            h.muster,
            any(move |state: State<Zustand<B, U>>, anfrage: Request| {
                huellen::huelle::<B, U>(state, h, anfrage)
            }),
        );
    }
    r.route_layer(middleware::from_fn_with_state(z.clone(), csrf::<B, U>))
        .route_layer(middleware::from_fn(pflicht))
        .route_layer(middleware::from_fn_with_state(z.clone(), sitzung::<B, U>))
        .route_layer(middleware::from_fn(aufloesen))
        // Statische Dateien wie whitenoise vor jeder Middleware: ohne Sitzung, Pflicht und CSRF.
        .route("/static/{*pfad}", axum::routing::get(pwa::statisch))
        .fallback(move |anfrage: Request| schraegstrich(Arc::clone(&alle), anfrage))
        .layer(middleware::from_fn(sicherheitsheader))
        .with_state(z)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nummern_nur_aus_ziffern() {
        assert!(pfad_gilt("/lernblock/{block}/", "/lernblock/12/"));
        assert!(!pfad_gilt("/lernblock/{block}/", "/lernblock/abc/"));
        assert!(!pfad_gilt("/lernblock/{block}/", "/lernblock/-1/"));
        assert!(pfad_gilt(
            "/tests/{test}/lernen/{modus}/",
            "/tests/3/lernen/irgendwas/"
        ));
        assert!(pfad_gilt(
            "/admin-backup/download/{datei}/",
            "/admin-backup/download/x.json/"
        ));
        assert!(pfad_gilt("/login/", "/login/"));
    }
}
