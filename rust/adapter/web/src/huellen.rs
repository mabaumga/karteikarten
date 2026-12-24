//! Seitenhüllen aller Routen der Django-Fassung (`urls.py`), die noch keinen eigenen Handler haben
//! (Etappe 3d). Sie liefern die Statuscodes aus `features/http/rollen.feature` in Djangos
//! Reihenfolge: Anmeldung (302 auf `/login/?next=`), Mitarbeiterrolle (302 auf `/`), Methode
//! (405), Objekt (404; ein fremder Test ist 404). Danach zeigt eine Seite ihre Hülle (200), eine
//! Aktion antwortet 501, bis Welle 4 und 5 sie füllen. Die Sicherung lädt noch nichts herunter und
//! führt wie Django bei unbekannter Datei auf `/admin-backup/` zurück.

use askama::Template;
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode};
use axum::response::{IntoResponse, Response};
use karteikarten_domain::id::{BenutzerId, EinheitId, KarteId, LehrwerkId, LernblockId, TestId};
use karteikarten_domain::ports::{Bestaende, Ergebnis, Umwelt};

use crate::anmelden::voller_pfad;
use crate::seiten::{self, html_mit_token};
use crate::{Angemeldet, CSRF_FELD, Zustand};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Zugang {
    /// `@login_required`
    Angemeldet,
    /// `@staff_required` (angemeldet und `is_staff`)
    Mitarbeiter,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Art {
    /// Seite (GET; ein POST folgt mit der Oberfläche)
    Seite,
    /// `@require_POST`
    NurPost,
    /// Herunterladen der Sicherung
    Sicherung,
}

/// Eine Route: Muster (Platzhalter nach Art des Objekts), Name aus `urls.py`, Zugang, Art.
#[derive(Debug)]
pub struct Huelle {
    pub muster: &'static str,
    pub name: &'static str,
    pub zugang: Zugang,
    pub art: Art,
}

const fn h(muster: &'static str, name: &'static str, zugang: Zugang, art: Art) -> Huelle {
    Huelle {
        muster,
        name,
        zugang,
        art,
    }
}

use Art::{NurPost, Seite, Sicherung};
use Zugang::{Angemeldet as A, Mitarbeiter as M};

/// 62 Routen; dazu kommen mit eigenem Handler `/login/`, `/logout/`, `/passwort-aendern/`,
/// `/manifest.json`, `/sw.js` und die drei Skripte (zusammen 70) sowie `/health/`.
pub static HUELLEN: &[Huelle] = &[
    h("/", "dashboard", A, Seite),
    h("/fortschritt/", "fortschritt", A, Seite),
    h("/mehr/", "mehr", A, Seite),
    h("/profil/", "profil", A, Seite),
    h("/meine-lernbloecke/", "meine_lernbloecke", A, Seite),
    h(
        "/meine-lernbloecke/speichern/",
        "lernbloecke_speichern",
        A,
        NurPost,
    ),
    h("/tests/", "test_liste", A, Seite),
    h("/tests/neu/", "test_create", A, Seite),
    h("/tests/{test}/", "test_detail", A, Seite),
    h("/tests/{test}/bearbeiten/", "test_edit", A, Seite),
    h("/tests/{test}/loeschen/", "test_loeschen", A, NurPost),
    h("/tests/{test}/lernen/", "test_lernen", A, Seite),
    h(
        "/tests/{test}/lernen/{modus}/",
        "test_lernen_modus",
        A,
        Seite,
    ),
    h(
        "/tests/{test}/zuruecksetzen/",
        "test_zuruecksetzen",
        A,
        NurPost,
    ),
    h("/tests/{test}/fortschritt/", "test_fortschritt", A, Seite),
    h(
        "/tests/{test}/karte/{karte}/entfernen/",
        "test_karte_entfernen",
        A,
        NurPost,
    ),
    h(
        "/lernblock/{block}/in-test/",
        "test_karten_uebernehmen",
        A,
        NurPost,
    ),
    h("/buecher/", "buecher", M, Seite),
    h("/buecher/neu/", "buch_create", M, Seite),
    h("/buecher/{buch}/", "buch_detail", M, Seite),
    h("/buecher/{buch}/bearbeiten/", "buch_edit", M, Seite),
    h("/buecher/{buch}/loeschen/", "buch_loeschen", M, NurPost),
    h("/buecher/{buch}/kapitel/neu/", "kapitel_create", M, Seite),
    h("/kapitel/{kapitel}/bearbeiten/", "kapitel_edit", M, Seite),
    h(
        "/kapitel/{kapitel}/loeschen/",
        "kapitel_loeschen",
        M,
        NurPost,
    ),
    h("/lernblock/neu/", "lernblock_create", M, Seite),
    h("/lernblock/{block}/", "lernblock_detail", A, Seite),
    h("/lernblock/{block}/bearbeiten/", "lernblock_edit", M, Seite),
    h(
        "/lernblock/{block}/loeschen/",
        "lernblock_delete",
        M,
        NurPost,
    ),
    h("/lernblock/{block}/karten/", "karten_liste", M, Seite),
    h("/lernblock/{block}/karten/neu/", "karte_create", M, Seite),
    h("/lernblock/{block}/karten/import/", "csv_import", M, Seite),
    h("/karte/{karte}/bearbeiten/", "karte_edit", M, Seite),
    h("/karte/{karte}/loeschen/", "karte_delete", M, NurPost),
    h("/lernblock/{block}/auswahl/", "kartenauswahl", A, Seite),
    h(
        "/lernblock/{block}/auswahl/aufheben/",
        "kartenauswahl_aufheben",
        A,
        NurPost,
    ),
    h(
        "/lernblock/{block}/fortschritt/",
        "lernblock_fortschritt",
        A,
        Seite,
    ),
    h("/lernblock/{block}/modus/", "modus_waehlen", A, Seite),
    h("/lernblock/{block}/lernen/", "lernen_starten", A, Seite),
    h(
        "/lernblock/{block}/lernen/klassisch/",
        "lernen_klassisch",
        A,
        Seite,
    ),
    h(
        "/lernblock/{block}/lernen/rueckwaerts/",
        "lernen_rueckwaerts",
        A,
        Seite,
    ),
    h(
        "/lernblock/{block}/lernen/multiple-choice/",
        "lernen_multiple_choice",
        A,
        Seite,
    ),
    h(
        "/lernblock/{block}/lernen/tippen/",
        "lernen_tippen",
        A,
        Seite,
    ),
    h(
        "/lernblock/{block}/lernen/zuruecksetzen/",
        "karten_zuruecksetzen",
        A,
        NurPost,
    ),
    h(
        "/lernen/kombiniert/auswahl/",
        "lernen_kombiniert_auswahl",
        A,
        Seite,
    ),
    h("/lernen/alles/", "lernen_alles", A, Seite),
    h("/lernen/kombiniert/", "lernen_kombiniert", A, Seite),
    h(
        "/lernen/kombiniert/multiple-choice/",
        "lernen_kombiniert_mc",
        A,
        Seite,
    ),
    h(
        "/lernen/kombiniert/tippen/",
        "lernen_kombiniert_tippen",
        A,
        Seite,
    ),
    h(
        "/lernen/kombiniert/zuruecksetzen/",
        "karten_zuruecksetzen_kombiniert",
        A,
        NurPost,
    ),
    h("/api/karte/{karte}/antwort/", "karte_antwort", A, NurPost),
    h(
        "/api/karte/{karte}/tippen/",
        "karte_tippen_antwort",
        A,
        NurPost,
    ),
    h("/api/sync/pull/", "sync_pull", A, Seite),
    h("/api/sync/push/", "sync_push", A, NurPost),
    h("/lernen/offline/", "lernen_offline", A, Seite),
    h("/admin-benutzer/", "benutzer_liste", M, Seite),
    h("/admin-benutzer/neu/", "benutzer_erstellen", M, Seite),
    h(
        "/admin-benutzer/{konto}/bearbeiten/",
        "benutzer_bearbeiten",
        M,
        Seite,
    ),
    h(
        "/admin-benutzer/{konto}/loeschen/",
        "benutzer_loeschen",
        M,
        NurPost,
    ),
    h("/admin-backup/", "backup_liste", M, Seite),
    h("/admin-backup/erstellen/", "backup_erstellen", M, NurPost),
    h(
        "/admin-backup/download/{datei}/",
        "backup_download",
        M,
        Sicherung,
    ),
];

#[derive(Template)]
#[template(path = "huelle.html")]
struct HuelleT<'a> {
    csrf_feld: &'a str,
    csrf: &'a str,
    name: &'a str,
    mitarbeiter: bool,
}

/// Gibt es jedes Objekt der Adresse (für dieses Konto)? Platzhalter in der Reihenfolge des Musters.
async fn objekte_da<B: Bestaende, U: Umwelt>(
    z: &Zustand<B, U>,
    muster: &str,
    pfad: &str,
    konto: BenutzerId,
) -> Ergebnis<bool> {
    let a = &z.anwendung;
    for (vorlage, teil) in muster.split('/').zip(pfad.split('/')) {
        let Some(art) = vorlage.strip_prefix('{').and_then(|r| r.strip_suffix('}')) else {
            continue;
        };
        let Ok(n) = teil.parse::<i64>() else {
            if matches!(art, "modus" | "datei") {
                continue;
            }
            return Ok(false);
        };
        let da = match art {
            "block" => a.lernblock(LernblockId::from_trusted(n)).await?.is_some(),
            "karte" => a.karte(KarteId::from_trusted(n)).await?.is_some(),
            "test" => a
                .eigener_test(konto, TestId::from_trusted(n))
                .await?
                .is_some(),
            "buch" => a.lehrwerk(LehrwerkId::from_trusted(n)).await?.is_some(),
            "kapitel" => a.einheit(EinheitId::from_trusted(n)).await?.is_some(),
            "konto" => a.konto(BenutzerId::from_trusted(n)).await?.is_some(),
            _ => true,
        };
        if !da {
            return Ok(false);
        }
    }
    Ok(true)
}

pub async fn huelle<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    h: &'static Huelle,
    anfrage: Request,
) -> Response {
    let Some(a) = anfrage.extensions().get::<Angemeldet>().cloned() else {
        return seiten::zur_anmeldung(&voller_pfad(&anfrage));
    };
    let mitarbeiter = a.konto.benutzer.ist_mitarbeiter;
    if h.zugang == Zugang::Mitarbeiter && !mitarbeiter {
        return seiten::umleitung("/");
    }
    let post = anfrage.method() == Method::POST;
    if h.art == Art::NurPost && !post {
        return seiten::nur_post();
    }
    match objekte_da(&z, h.muster, anfrage.uri().path(), a.konto.benutzer.id).await {
        Ok(true) => {}
        Ok(false) => return seiten::nicht_gefunden(),
        Err(e) => return seiten::fehler_500(&e),
    }
    if h.art == Art::Sicherung {
        return seiten::umleitung("/admin-backup/");
    }
    if post {
        return (
            StatusCode::NOT_IMPLEMENTED,
            "Diese Aktion folgt mit der Oberfläche (Welle 4 und 5).",
        )
            .into_response();
    }
    html_mit_token(&z, anfrage.headers(), StatusCode::OK, |csrf| {
        HuelleT {
            csrf_feld: CSRF_FELD,
            csrf,
            name: h.name,
            mitarbeiter,
        }
        .render()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn siebzig_routen_wie_urls_py() {
        assert_eq!(HUELLEN.len() + 8, 70);
        let mut muster: Vec<&str> = HUELLEN.iter().map(|h| h.muster).collect();
        muster.sort_unstable();
        muster.dedup();
        assert_eq!(muster.len(), HUELLEN.len(), "kein Muster doppelt");
    }
}
