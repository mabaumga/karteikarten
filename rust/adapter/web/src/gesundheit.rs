//! `/health/` im Contract der Flotte (`chassis-web`): offen, JSON, Prüfung der Datenbank. Wie in
//! Django ohne Beschränkung der Methode; ein POST braucht trotzdem das CSRF-Token (Middleware).

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use chassis_web::gesundheit::{Pruefung, Status, bericht};
use karteikarten_domain::ports::{Bestaende, Umwelt};

use crate::Zustand;

pub async fn health<B: Bestaende, U: Umwelt>(State(z): State<Zustand<B, U>>) -> Response {
    let pruefung = match (z.einstellungen.datenbank)().await {
        Ok(()) => Pruefung::neu("datenbank", Status::Healthy, "Verbindung erfolgreich"),
        Err(e) => Pruefung::neu("datenbank", Status::Unhealthy, &format!("Fehler: {e}")),
    };
    let zeit = z
        .anwendung
        .jetzt()
        .format("%Y-%m-%dT%H:%M:%S%.6f+00:00")
        .to_string();
    let (status, koerper) = bericht(&[pruefung], &z.einstellungen.version, &zeit);
    (
        StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
        Json(koerper),
    )
        .into_response()
}
