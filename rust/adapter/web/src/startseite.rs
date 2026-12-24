//! Paket 5a der Welle 5 (KK-36): Startseite, Fortschritt (gesamt und je Block), Mehr, Profil,
//! Blockauswahl. Verhalten wie `dashboard`, `fortschritt`, `lernblock_fortschritt`, `mehr`,
//! `profil`, `meine_lernbloecke` und `lernbloecke_speichern` in `views.py`.

use askama::Template;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::response::Response;
use axum::routing::any;
use karteikarten_domain::anwendung::auswertung::Startseite;
use karteikarten_domain::anwendung::blockauswahl::{
    Auswahlfilter, Blockauswahl, Profilergebnis, Profilseite,
};
use karteikarten_domain::id::{JahrgangsstufeId, LernblockId, SchulfachId};
use karteikarten_domain::ports::{Bestaende, Umwelt};
use karteikarten_domain::statistik::{Problemkarte, quote};

use crate::ansicht::{Blockzeile, Kennzahlen};
use crate::format;
use crate::rahmen::{Rahmen, Seite, Sitzungsdaten, abfrage, angemeldet, felder, umleiten, zahl};
use crate::{Routen, Zustand, seiten};

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    vec![
        ("/", any(startseite::<B, U>)),
        ("/fortschritt/", any(fortschritt::<B, U>)),
        (
            "/lernblock/{block}/fortschritt/",
            any(lernblock_fortschritt::<B, U>),
        ),
        ("/mehr/", any(mehr::<B, U>)),
        ("/profil/", any(profil::<B, U>)),
        ("/meine-lernbloecke/", any(meine_lernbloecke::<B, U>)),
        (
            "/meine-lernbloecke/speichern/",
            any(lernbloecke_speichern::<B, U>),
        ),
    ]
}

macro_rules! oder_antwort {
    ($e:expr) => {
        match $e {
            Ok(wert) => wert,
            Err(antwort) => return antwort,
        }
    };
}

macro_rules! oder_500 {
    ($e:expr) => {
        match $e.await {
            Ok(wert) => wert,
            Err(fehler) => return seiten::fehler_500(&fehler),
        }
    };
}

/// Die Nummer im Pfad an Stelle `stelle` (nach `/` getrennt), schon von `aufloesen` geprüft.
pub(crate) fn pfadnummer(anfrage: &Request, stelle: usize) -> i64 {
    anfrage
        .uri()
        .path()
        .split('/')
        .nth(stelle)
        .and_then(zahl)
        .unwrap_or_default()
}

// --- Startseite ----------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "startseite.html")]
struct StartT {
    r: Rahmen,
    s: Startseite,
    filter_fach: String,
    zeilen: Vec<Blockzeile>,
}

pub async fn startseite<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let filter = zahl(abfrage(&anfrage).wert("fach")).map(SchulfachId::from_trusted);
    let s = oder_500!(z.anwendung.startseite(a.konto.benutzer.id, filter));
    let zeilen = s
        .bloecke
        .iter()
        .map(|b| Blockzeile::aus(b, format!("/lernblock/{}/", b.block.block.id)))
        .collect();
    Seite::neu(&z, &anfrage, &a, "start")
        .zeigen(|r| {
            StartT {
                r,
                filter_fach: s.filter.map(|f| f.to_string()).unwrap_or_default(),
                s,
                zeilen,
            }
            .render()
        })
        .await
}

// --- Fortschritt ---------------------------------------------------------------------------

struct BlockV {
    id: LernblockId,
    name: String,
    k: Kennzahlen,
}

struct LehrwerkV {
    name: String,
    k: Kennzahlen,
    bloecke: Vec<BlockV>,
}

struct FachV {
    name: String,
    k: Kennzahlen,
    lehrwerke: Vec<LehrwerkV>,
}

#[derive(Template)]
#[template(path = "fortschritt.html")]
struct FortschrittT {
    r: Rahmen,
    streak: i64,
    k: Kennzahlen,
    faecher: Vec<FachV>,
    hat_bloecke: bool,
}

pub async fn fortschritt<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let f = oder_500!(z.anwendung.fortschrittsseite(a.konto.benutzer.id));
    let faecher = f
        .schulfaecher
        .iter()
        .map(|fach| FachV {
            name: fach.name.clone(),
            k: Kennzahlen::aus_summe(&fach.summe),
            lehrwerke: fach
                .lehrwerke
                .iter()
                .map(|lw| LehrwerkV {
                    name: lw.name.clone(),
                    k: Kennzahlen::aus_summe(&lw.summe),
                    bloecke: lw
                        .bloecke
                        .iter()
                        .map(|b| BlockV {
                            id: b.block.block.id,
                            name: b.block.block.name.clone(),
                            k: Kennzahlen::aus_auswertung(&b.auswertung),
                        })
                        .collect(),
                })
                .collect(),
        })
        .collect();
    let t = FortschrittT {
        r: Rahmen::leer(),
        streak: f.statistik.streak,
        k: Kennzahlen::aus_summe(&f.summe),
        faecher,
        hat_bloecke: !f.bloecke.is_empty(),
    };
    Seite::neu(&z, &anfrage, &a, "fortschritt")
        .zeigen(|r| FortschrittT { r, ..t }.render())
        .await
}

struct TagV {
    gelernt: i64,
    richtig: i64,
    hoehe: i64,
    anteil_richtig: i64,
    wochentag: &'static str,
}

#[derive(Template)]
#[template(path = "lernblock_fortschritt.html")]
struct BlockfortschrittT {
    r: Rahmen,
    id: LernblockId,
    name: String,
    k: Kennzahlen,
    zuletzt: Option<String>,
    problemkarten: Vec<Problemkarte>,
    verlauf: Vec<TagV>,
}

pub async fn lernblock_fortschritt<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = LernblockId::from_trusted(pfadnummer(&anfrage, 2));
    let Some(b) = oder_500!(z.anwendung.block_auswerten(a.konto.benutzer.id, id)) else {
        return seiten::nicht_gefunden();
    };
    let au = &b.auswertung;
    let t = BlockfortschrittT {
        r: Rahmen::leer(),
        id,
        name: b.block.block.name.clone(),
        k: Kennzahlen::aus_auswertung(au),
        zuletzt: au
            .zuletzt_gelernt
            .map(|t| format::tag_monat(z.anwendung.lokaler_tag(t))),
        problemkarten: au.problemkarten.clone(),
        verlauf: au
            .verlauf
            .iter()
            .map(|tag| TagV {
                gelernt: tag.gelernt,
                richtig: tag.richtig,
                hoehe: if tag.hoehe == 0 {
                    4
                } else {
                    tag.hoehe.clamp(0, 100)
                },
                anteil_richtig: tag.anteil_richtig.clamp(0, 100),
                wochentag: format::wochentag_kurz(tag.datum),
            })
            .collect(),
    };
    Seite::neu(&z, &anfrage, &a, "fortschritt")
        .zeigen(|r| BlockfortschrittT { r, ..t }.render())
        .await
}

// --- Mehr ----------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "mehr.html")]
struct MehrT {
    r: Rahmen,
}

pub async fn mehr<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    Seite::neu(&z, &anfrage, &a, "mehr")
        .zeigen(|r| MehrT { r }.render())
        .await
}

// --- Profil --------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "profil.html")]
struct ProfilT {
    r: Rahmen,
    p: Profilseite,
    stufe: String,
    erfolgsquote: i64,
    fehler: &'static str,
}

pub async fn profil<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let konto = a.konto.benutzer.id;
    let mut fehler = "";
    if anfrage.method() == Method::POST {
        let f = felder(&anfrage);
        match oder_500!(z.anwendung.profil_speichern(
            konto,
            f.wert("first_name"),
            f.wert("last_name"),
            f.wert("jahrgangsstufe"),
        )) {
            Profilergebnis::Gespeichert => return seiten::umleitung("/profil/"),
            Profilergebnis::UnbekannteStufe => fehler = "Diese Jahrgangsstufe gibt es nicht.",
        }
    }
    let Some(p) = oder_500!(z.anwendung.profilseite(konto)) else {
        return seiten::nicht_gefunden();
    };
    let s = &p.statistik;
    let erfolgsquote = if s.gesamt_gelernt <= 0 {
        0
    } else {
        quote(
            usize::try_from(s.gesamt_richtig).unwrap_or(0),
            usize::try_from(s.gesamt_gelernt).unwrap_or(1),
        )
    };
    Seite::neu(&z, &anfrage, &a, "mehr")
        .zeigen(|r| {
            ProfilT {
                r,
                stufe: p
                    .statistik
                    .bevorzugte_jahrgangsstufe
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
                p,
                erfolgsquote,
                fehler,
            }
            .render()
        })
        .await
}

// --- Blockauswahl --------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "meine_lernbloecke.html")]
struct AuswahlT {
    r: Rahmen,
    a: Blockauswahl,
    filter_fach: String,
    filter_stufe: String,
    nur_ausgewaehlt: bool,
}

pub async fn meine_lernbloecke<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let q = abfrage(&anfrage);
    // Django filtert mit dem rohen Text; Text, der keine Nummer ist, wirkt hier als kein Filter
    // (widersprueche.md Nr. 2).
    let filter = Auswahlfilter {
        schulfach: zahl(q.wert("fach")).map(SchulfachId::from_trusted),
        stufe: zahl(q.wert("stufe")).map(JahrgangsstufeId::from_trusted),
        nur_ausgewaehlt: q.wert("ausgewaehlt") == "1",
        ohne_parameter: q.0.is_empty(),
    };
    let auswahl = oder_500!(z.anwendung.blockauswahl(a.konto.benutzer.id, &filter));
    let filter_stufe = if q.wert("stufe").is_empty() {
        auswahl.stufe.map(|s| s.to_string()).unwrap_or_default()
    } else {
        q.wert("stufe").to_string()
    };
    let t = AuswahlT {
        r: Rahmen::leer(),
        a: auswahl,
        filter_fach: q.wert("fach").to_string(),
        filter_stufe,
        nur_ausgewaehlt: filter.nur_ausgewaehlt,
    };
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .mit_meldungen()
        .zeigen(|r| AuswahlT { r, ..t }.render())
        .await
}

pub async fn lernbloecke_speichern<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let f = felder(&anfrage);
    let nummern = |name: &str| -> Vec<LernblockId> {
        f.alle(name)
            .into_iter()
            .filter_map(zahl)
            .map(LernblockId::from_trusted)
            .collect()
    };
    let (gewaehlt, sichtbar) = (nummern("bloecke"), nummern("sichtbar"));
    // Unbekannte Blocknummern übergeht der Port (Django: 500 am Fremdschlüssel;
    // verbesserungen.md Nr. 6).
    let anzahl = oder_500!(z.anwendung.blockwahl_speichern(
        a.konto.benutzer.id,
        &gewaehlt,
        &sichtbar
    ));
    let mut daten = Sitzungsdaten::von(&a);
    daten.melden(
        "success",
        format!("Gespeichert — du lernst jetzt {anzahl} Blöcke."),
    );
    umleiten(&z, &a, &mut daten, "/meine-lernbloecke/").await
}
