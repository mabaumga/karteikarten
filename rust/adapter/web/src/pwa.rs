//! Die PWA-Hüllen: Manifest, Service Worker und drei Skripte, offen und unverändert aus der
//! Django-Fassung übernommen (`pwa/`). Welle 4 (KK-35) passt sie an: neuer Cache-Name,
//! `Cache-Control: no-cache` für `/sw.js`, Bootstrap aus `/static/`, KK-38.

use axum::http::header;
use axum::response::{IntoResponse, Response};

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
    datei(JS, include_str!("../pwa/sw.js"))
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
