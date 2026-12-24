//! Die PWA-Hüllen (Manifest, Service Worker, drei Skripte) und die statischen Dateien unter
//! `/static/` (Bootstrap, Bootstrap Icons, Symbole), alles offen. Welle 4 (KK-35) hat sie aus der
//! Django-Fassung übernommen und angepasst: eigener Cache-Name im Service Worker,
//! `Cache-Control: no-cache` für `/sw.js` (der Browser fragt bei jedem Start nach einer neuen
//! Fassung), Bootstrap aus `/static/` statt vom CDN, keine Inline-Handler und kein `style=` im
//! erzeugten HTML (CSP), Symbole als Dateien statt `data:`-Adresse. `sync.js` trägt den KK-38-Fix
//! (Umleitung zur Anmeldung ist kein Erfolg); geprüft mit `tests/js/` (Test `pwa_js`).

use axum::extract::Path;
use axum::http::header;
use axum::response::{IntoResponse, Response};

use crate::seiten;

const JS: &str = "application/javascript";

fn datei(art: &'static str, inhalt: &'static str) -> Response {
    ([(header::CONTENT_TYPE, art)], inhalt).into_response()
}

pub async fn manifest() -> Response {
    datei(
        "application/manifest+json",
        include_str!("../pwa/manifest.json"),
    )
}

pub async fn service_worker() -> Response {
    (
        [
            (header::CONTENT_TYPE, JS),
            (header::CACHE_CONTROL, "no-cache"),
        ],
        include_str!("../pwa/sw.js"),
    )
        .into_response()
}

pub async fn db() -> Response {
    datei(JS, include_str!("../pwa/db.js"))
}

pub async fn sync() -> Response {
    datei(JS, include_str!("../pwa/sync.js"))
}

pub async fn offline_lernen() -> Response {
    datei(JS, include_str!("../pwa/offline-learning.js"))
}

/// Ein Jahr für Dateien mit Version im Pfad, ein Tag für die Symbole.
const LANGE: &str = "public, max-age=31536000, immutable";
const EIN_TAG: &str = "public, max-age=86400";
const EINE_STUNDE: &str = "public, max-age=3600";

/// Die statischen Dateien: Pfad unter `/static/`, Inhaltstyp, Zwischenspeicher, Inhalt.
static STATISCH: &[(&str, &str, &str, &[u8])] = &[
    (
        "bootstrap/5.3.2/bootstrap.min.css",
        "text/css; charset=utf-8",
        LANGE,
        include_bytes!("../static/bootstrap/5.3.2/bootstrap.min.css"),
    ),
    (
        "bootstrap/5.3.2/bootstrap.bundle.min.js",
        "application/javascript; charset=utf-8",
        LANGE,
        include_bytes!("../static/bootstrap/5.3.2/bootstrap.bundle.min.js"),
    ),
    (
        "bootstrap-icons/1.11.1/bootstrap-icons.css",
        "text/css; charset=utf-8",
        LANGE,
        include_bytes!("../static/bootstrap-icons/1.11.1/bootstrap-icons.css"),
    ),
    (
        "bootstrap-icons/1.11.1/fonts/bootstrap-icons.woff2",
        "font/woff2",
        LANGE,
        include_bytes!("../static/bootstrap-icons/1.11.1/fonts/bootstrap-icons.woff2"),
    ),
    (
        "bootstrap-icons/1.11.1/fonts/bootstrap-icons.woff",
        "font/woff",
        LANGE,
        include_bytes!("../static/bootstrap-icons/1.11.1/fonts/bootstrap-icons.woff"),
    ),
    (
        "symbole/symbol.svg",
        "image/svg+xml",
        EIN_TAG,
        include_bytes!("../static/symbole/symbol.svg"),
    ),
    (
        "symbole/symbol-192.png",
        "image/png",
        EIN_TAG,
        include_bytes!("../static/symbole/symbol-192.png"),
    ),
    (
        "symbole/symbol-512.png",
        "image/png",
        EIN_TAG,
        include_bytes!("../static/symbole/symbol-512.png"),
    ),
    // Welle 5 (KK-36): Stile und Skripte der Seiten (CSP ohne Inline). Ohne Version im Pfad,
    // deshalb nur eine Stunde.
    (
        "karteikarten.css",
        "text/css; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/karteikarten.css"),
    ),
    (
        "js/seite.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/seite.js"),
    ),
    (
        "js/meine-lernbloecke.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/meine-lernbloecke.js"),
    ),
    (
        "js/test-lernen-karte.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/test-lernen-karte.js"),
    ),
    (
        "js/test-lernen-mc.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/test-lernen-mc.js"),
    ),
    (
        "js/test-lernen-tippen.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/test-lernen-tippen.js"),
    ),
    (
        "js/lernen-karte.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/lernen-karte.js"),
    ),
    (
        "js/lernen-multiple-choice.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/lernen-multiple-choice.js"),
    ),
    (
        "js/lernen-tippen.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/lernen-tippen.js"),
    ),
    (
        "js/kartenauswahl.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/kartenauswahl.js"),
    ),
    (
        "js/lernen-kombiniert-auswahl.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/lernen-kombiniert-auswahl.js"),
    ),
    (
        "js/lernblock-detail.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/lernblock-detail.js"),
    ),
    (
        "js/lernen-offline.js",
        "application/javascript; charset=utf-8",
        EINE_STUNDE,
        include_bytes!("../static/js/lernen-offline.js"),
    ),
];

/// `/static/<pfad>`: eine der eingebauten Dateien, sonst 404.
pub async fn statisch(Path(pfad): Path<String>) -> Response {
    match STATISCH.iter().find(|(p, ..)| *p == pfad) {
        Some((_, art, speicher, inhalt)) => (
            [
                (header::CONTENT_TYPE, *art),
                (header::CACHE_CONTROL, *speicher),
            ],
            *inhalt,
        )
            .into_response(),
        None => seiten::nicht_gefunden(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Was der Service Worker vorab lädt und das Manifest nennt, liefert der Dienst aus.
    #[test]
    fn service_worker_und_manifest_nennen_nur_vorhandene_dateien() {
        let sw = include_str!("../pwa/sw.js");
        let manifest = include_str!("../pwa/manifest.json");
        for text in [sw, manifest] {
            for teil in text
                .split(['\'', '"'])
                .filter(|t| t.starts_with("/static/") && t.len() > "/static/".len())
            {
                let rest = teil.trim_start_matches("/static/");
                assert!(STATISCH.iter().any(|(p, ..)| *p == rest), "{teil}");
            }
        }
        assert!(sw.contains("const CACHE_NAME = 'karteikarten-rs-v1';"));
        assert!(!sw.contains("cdn.jsdelivr.net"));
    }

    /// Unter der CSP wirken Inline-Handler und `style=` im erzeugten HTML nicht.
    #[test]
    fn skripte_ohne_inline_handler_und_style_attribut() {
        for (name, text) in [
            ("db.js", include_str!("../pwa/db.js")),
            ("sync.js", include_str!("../pwa/sync.js")),
            (
                "offline-learning.js",
                include_str!("../pwa/offline-learning.js"),
            ),
        ] {
            assert!(!text.contains("style=\""), "{name}: style=");
            for wort in text.split(|z: char| !z.is_ascii_alphanumeric() && z != '=') {
                let handler = wort.starts_with("on")
                    && wort.ends_with('=')
                    && wort.len() > 3
                    && wort[2..wort.len() - 1]
                        .chars()
                        .all(|z| z.is_ascii_lowercase());
                assert!(!handler, "{name}: {wort}");
            }
        }
    }
}
