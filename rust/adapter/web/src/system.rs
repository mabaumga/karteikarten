//! Systemseiten aus dem Chassis (KK-41): `chassis-system-web` unter `/system` (Übersicht,
//! Changelog, Logs, Status, Umgebung, `status.json` mit Bearer-Token). Die Django-Fassung hatte
//! keine Systemseiten (`app-info.yml`: `system_menu: missing`); sie sind eine bewusste Ergänzung.
//!
//! - **Zugang** wie die Verwaltung: angemeldet und Mitarbeiter. Ohne Anmeldung leitet das Chassis
//!   auf `/login/?next=…`, ohne Mitarbeiterrolle antwortet es 403 (Djangos `staff_required` leitet
//!   auf `/`; die Seiten gab es dort nicht, deshalb gilt die Regel des Chassis).
//! - **Rahmen** ist `basis.html` (Navigation, Reiter „Mehr“); mit `HX-Request` nur das Fragment.
//! - **`/health/`** bleibt der eigene Handler (`gesundheit.rs`): Django-Vertrag samt Pflicht-Weiche
//!   und CSRF bei POST. `chassis_system_web::health` (ohne beides) wird nicht eingehängt (E11).
//! - Sitzung, Pflicht zum Kennwortwechsel und CSRF laufen wie bei jeder Route (die Schichten im
//!   Router legen sich auch um diese Routen).

use std::future::Future;
use std::sync::Arc;

use askama::Template;
use axum::Router;
use axum::http::request::Parts;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chassis_system::logs::DateiTail;
use chassis_system::uebersicht::BuildInfo;
use chassis_system_web::{Pruefung as Befund, Seite, Status, SystemSeiten, Tiefe, Wirt, Zugang};
use karteikarten_domain::ports::{Bestaende, Umwelt};

use crate::rahmen::{Rahmen, rahmen_fuer};
use crate::seiten::{HTML, html_mit_token, umleitung};
use crate::{Angemeldet, Zustand};

/// Pfad, unter dem die Systemseiten hängen.
pub const BASIS: &str = "/system";

/// Was `zugang` an den Rahmen weiterreicht: das Konto und die Kopfzeilen (für das CSRF-Cookie).
pub struct Anmeldung {
    konto: Angemeldet,
    kopf: HeaderMap,
}

/// Der Port `Wirt` des Chassis für die Rust-Fassung.
pub struct KarteikartenWirt<B, U> {
    z: Zustand<B, U>,
}

#[derive(Template)]
#[template(path = "system.html")]
struct SystemT<'a> {
    r: Rahmen,
    titel: &'a str,
    inhalt: &'a str,
}

impl<B: Bestaende, U: Umwelt> Wirt for KarteikartenWirt<B, U> {
    type Anmeldung = Anmeldung;

    fn zugang(&self, teile: &Parts) -> impl Future<Output = Zugang<Anmeldung>> + Send {
        let zugang = match teile.extensions.get::<Angemeldet>() {
            None => Zugang::Anonym,
            Some(a) if !a.konto.benutzer.ist_mitarbeiter => Zugang::OhneRecht,
            Some(a) => Zugang::Erlaubt(Anmeldung {
                konto: a.clone(),
                kopf: teile.headers.clone(),
            }),
        };
        std::future::ready(zugang)
    }

    fn pruefungen(&self, _tiefe: Tiefe) -> impl Future<Output = Vec<Befund>> + Send {
        let datenbank = Arc::clone(&self.z.einstellungen.datenbank);
        async move {
            vec![match datenbank().await {
                Ok(()) => Befund::neu("datenbank", Status::Healthy, "Verbindung erfolgreich"),
                Err(e) => Befund::neu("datenbank", Status::Unhealthy, &format!("Fehler: {e}")),
            }]
        }
    }

    fn rahmen(&self, anmeldung: &Anmeldung, seite: Seite) -> Response {
        if seite.htmx {
            return (StatusCode::OK, [(header::CONTENT_TYPE, HTML)], seite.inhalt).into_response();
        }
        html_mit_token(&self.z, &anmeldung.kopf, StatusCode::OK, |csrf| {
            SystemT {
                r: rahmen_fuer(&self.z, Some(&anmeldung.konto), "mehr", csrf, Vec::new()),
                titel: seite.titel,
                inhalt: &seite.inhalt,
            }
            .render()
        })
    }
}

/// Die Systemseiten als Router zum Einhängen unter [`BASIS`].
pub(crate) fn router<B: Bestaende, U: Umwelt>(z: &Zustand<B, U>) -> Router<Zustand<B, U>> {
    let e = &z.einstellungen;
    let build = BuildInfo::neu("Karteikarten", &e.version)
        .mit_commit(&e.commit)
        .mit_gebaut(&e.gebaut);
    let mut seiten = SystemSeiten::neu(build, BASIS)
        .mit_changelog(include_str!("../../../../CHANGELOG.md"))
        .mit_tiefen_token(e.tiefen_token.clone())
        .mit_anmeldung("/login/");
    if let Some(pfad) = crate::protokoll::datei() {
        seiten = seiten.mit_logs(DateiTail::neu(pfad.clone()));
    }
    chassis_system_web::router(Arc::new(KarteikartenWirt { z: z.clone() }), seiten)
}

/// `/system/` mit Schrägstrich: Die Übersicht liegt unter `/system` (axum `nest`), wie im Chassis.
pub(crate) async fn mit_schraegstrich() -> Response {
    umleitung(BASIS)
}
