//! Paket 5d der Welle 5 (KK-36): Verwaltung des Lernstoffs für Mitarbeiter: Blöcke, Karten,
//! CSV-Import, Bücher, Kapitel. Wie `lernblock_*`, `karten_liste`, `karte_*`, `csv_import`,
//! `buecher`, `buch_*`, `kapitel_*` in `views.py`: erst `staff_required`, dann `require_POST`, dann
//! das Objekt (404).

use askama::Template;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::response::Response;
use axum::routing::any;
use karteikarten_domain::anwendung::verwaltung::{
    Blockformular, Buchansicht, Buchformular, Kapitelansicht, Kapitelformular, Kartenergebnis,
};
use karteikarten_domain::id::{EinheitId, KarteId, LehrwerkId, LernblockId};
use karteikarten_domain::lernstoff::{Jahrgangsstufe, Schulfach};
use karteikarten_domain::ports::{Bestaende, Buch, Kapitel, Kartendaten, Umwelt};

use crate::rahmen::{
    Rahmen, Seite, Sitzungsdaten, abfrage, felder, mitarbeiter, pfadnummer, umleiten,
};
use crate::{Dateien, Routen, Zustand, seiten};

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    vec![
        ("/lernblock/neu/", any(block_neu::<B, U>)),
        (
            "/lernblock/{block}/bearbeiten/",
            any(block_bearbeiten::<B, U>),
        ),
        ("/lernblock/{block}/loeschen/", any(block_loeschen::<B, U>)),
        ("/lernblock/{block}/karten/", any(karten_liste::<B, U>)),
        ("/lernblock/{block}/karten/neu/", any(karte_neu::<B, U>)),
        ("/lernblock/{block}/karten/import/", any(csv_import::<B, U>)),
        ("/karte/{karte}/bearbeiten/", any(karte_bearbeiten::<B, U>)),
        ("/karte/{karte}/loeschen/", any(karte_loeschen::<B, U>)),
        ("/buecher/", any(buecher::<B, U>)),
        ("/buecher/neu/", any(buch_neu::<B, U>)),
        ("/buecher/{buch}/", any(buch_detail::<B, U>)),
        ("/buecher/{buch}/bearbeiten/", any(buch_bearbeiten::<B, U>)),
        ("/buecher/{buch}/loeschen/", any(buch_loeschen::<B, U>)),
        ("/buecher/{buch}/kapitel/neu/", any(kapitel_neu::<B, U>)),
        (
            "/kapitel/{kapitel}/bearbeiten/",
            any(kapitel_bearbeiten::<B, U>),
        ),
        (
            "/kapitel/{kapitel}/loeschen/",
            any(kapitel_loeschen::<B, U>),
        ),
    ]
}

fn ist_post(anfrage: &Request) -> bool {
    anfrage.method() == Method::POST
}

/// `|truncatewords:20`: höchstens 20 Wörter, sonst mit „ …“.
fn wortgrenze(text: &str, woerter: usize) -> String {
    let teile: Vec<&str> = text.split_whitespace().collect();
    if teile.len() <= woerter {
        return text.to_string();
    }
    format!("{} …", teile[..woerter].join(" "))
}

// --- Blöcke --------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "lernblock_form.html")]
struct BlockformT {
    r: Rahmen,
    aktion: &'static str,
    name: String,
    beschreibung: String,
    lehrbuch: String,
    bidirektional: bool,
    einheit: String,
    buecher: Vec<(Buch, Vec<Kapitel>)>,
}

fn blockformular(anfrage: &Request) -> Blockformular {
    let f = felder(anfrage);
    Blockformular {
        name: f.wert("name").to_string(),
        beschreibung: f.wert("beschreibung").to_string(),
        lehrbuch: f.wert("lehrbuch").to_string(),
        bidirektional: f.wert("bidirektional") == "on",
        einheit: f.wert("lehrwerk_unit").to_string(),
    }
}

pub async fn block_neu<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    if ist_post(&anfrage) {
        let f = blockformular(&anfrage);
        if let Some(id) = oder_500!(z.anwendung.block_anlegen(a.konto.benutzer.id, &f)) {
            return seiten::umleitung(&format!("/lernblock/{id}/"));
        }
    }
    let buecher = oder_500!(z.anwendung.buecher_mit_kapiteln());
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| {
            BlockformT {
                r,
                aktion: "Erstellen",
                name: String::new(),
                beschreibung: String::new(),
                lehrbuch: String::new(),
                bidirektional: false,
                einheit: String::new(),
                buecher,
            }
            .render()
        })
        .await
}

pub async fn block_bearbeiten<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let id = LernblockId::from_trusted(pfadnummer(&anfrage, 2));
    let Some(e) = oder_500!(z.anwendung.lernblock(id)) else {
        return seiten::nicht_gefunden();
    };
    if ist_post(&anfrage) {
        let f = blockformular(&anfrage);
        oder_500!(z.anwendung.block_aendern(id, &f));
        return seiten::umleitung(&format!("/lernblock/{id}/"));
    }
    let buecher = oder_500!(z.anwendung.buecher_mit_kapiteln());
    let b = e.block;
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| {
            BlockformT {
                r,
                aktion: "Bearbeiten",
                name: b.name,
                beschreibung: b.beschreibung,
                lehrbuch: b.lehrbuch,
                bidirektional: b.bidirektional,
                einheit: b.einheit.map(|e| e.to_string()).unwrap_or_default(),
                buecher,
            }
            .render()
        })
        .await
}

pub async fn block_loeschen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let _a = oder_antwort!(mitarbeiter(&anfrage));
    if !ist_post(&anfrage) {
        return seiten::nur_post();
    }
    let id = LernblockId::from_trusted(pfadnummer(&anfrage, 2));
    match oder_500!(z.anwendung.block_loeschen(id)) {
        Some(()) => seiten::umleitung("/"),
        None => seiten::nicht_gefunden(),
    }
}

// --- Karten --------------------------------------------------------------------------------

struct ZeileV {
    id: KarteId,
    begriff: String,
    definition: String,
    stufe: u8,
}

#[derive(Template)]
#[template(path = "karten_liste.html")]
struct KartenlisteT {
    r: Rahmen,
    block_id: LernblockId,
    block_name: String,
    suche: String,
    karten: Vec<ZeileV>,
}

pub async fn karten_liste<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let id = LernblockId::from_trusted(pfadnummer(&anfrage, 2));
    let suche = abfrage(&anfrage).wert("suche").trim().to_string();
    let Some((e, zeilen)) = oder_500!(z.anwendung.kartenliste(a.konto.benutzer.id, id, &suche))
    else {
        return seiten::nicht_gefunden();
    };
    let karten = zeilen
        .into_iter()
        .map(|z| ZeileV {
            id: z.karte.id,
            definition: wortgrenze(&z.karte.definition, 20),
            begriff: z.karte.begriff,
            stufe: z.stufe,
        })
        .collect();
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| {
            KartenlisteT {
                r,
                block_id: id,
                block_name: e.block.name,
                suche,
                karten,
            }
            .render()
        })
        .await
}

#[derive(Template)]
#[template(path = "karte_form.html")]
struct KarteformT {
    r: Rahmen,
    aktion: &'static str,
    neu: bool,
    block_id: LernblockId,
    k: Kartendaten,
    fehler: String,
}

fn kartendaten(anfrage: &Request) -> Kartendaten {
    let f = felder(anfrage);
    Kartendaten {
        begriff: f.wert("begriff").to_string(),
        definition: f.wert("definition").to_string(),
        beispiele: f.wert("beispiele").to_string(),
        zusatz_label: f.wert("zusatz_label").to_string(),
        zusatz_wert: f.wert("zusatz_wert").to_string(),
    }
}

fn doppelt(begriff: &str) -> String {
    format!("„{begriff}“ gibt es in diesem Block schon.")
}

pub async fn karte_neu<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let block = LernblockId::from_trusted(pfadnummer(&anfrage, 2));
    if oder_500!(z.anwendung.lernblock(block)).is_none() {
        return seiten::nicht_gefunden();
    }
    let mut fehler = String::new();
    if ist_post(&anfrage) {
        let d = kartendaten(&anfrage);
        match oder_500!(z.anwendung.karte_anlegen(block, &d)) {
            Some(Kartenergebnis::Gespeichert { .. }) => {
                let weitere = !felder(&anfrage).wert("weitere").is_empty();
                let ziel = if weitere {
                    format!("/lernblock/{block}/karten/neu/")
                } else {
                    format!("/lernblock/{block}/karten/")
                };
                return seiten::umleitung(&ziel);
            }
            Some(Kartenergebnis::Doppelt(b)) => fehler = doppelt(&b),
            Some(Kartenergebnis::Unvollstaendig) => {}
            None => return seiten::nicht_gefunden(),
        }
    }
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| {
            KarteformT {
                r,
                aktion: "Erstellen",
                neu: true,
                block_id: block,
                k: Kartendaten::default(),
                fehler,
            }
            .render()
        })
        .await
}

pub async fn karte_bearbeiten<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let id = KarteId::from_trusted(pfadnummer(&anfrage, 2));
    if oder_500!(z.anwendung.karte(id)).is_none() {
        return seiten::nicht_gefunden();
    }
    let mut fehler = String::new();
    if ist_post(&anfrage) {
        let d = kartendaten(&anfrage);
        match oder_500!(z.anwendung.karte_aendern(id, &d)) {
            Some(Kartenergebnis::Gespeichert { block, .. }) => {
                return seiten::umleitung(&format!("/lernblock/{block}/karten/"));
            }
            Some(Kartenergebnis::Doppelt(b)) => fehler = doppelt(&b),
            Some(Kartenergebnis::Unvollstaendig) => {}
            None => return seiten::nicht_gefunden(),
        }
    }
    let Some(k) = oder_500!(z.anwendung.karte(id)) else {
        return seiten::nicht_gefunden();
    };
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| {
            KarteformT {
                r,
                aktion: "Bearbeiten",
                neu: false,
                block_id: k.lernblock,
                k: Kartendaten {
                    begriff: k.begriff,
                    definition: k.definition,
                    beispiele: k.beispiele,
                    zusatz_label: k.zusatz_label,
                    zusatz_wert: k.zusatz_wert,
                },
                fehler,
            }
            .render()
        })
        .await
}

pub async fn karte_loeschen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let _a = oder_antwort!(mitarbeiter(&anfrage));
    if !ist_post(&anfrage) {
        return seiten::nur_post();
    }
    let id = KarteId::from_trusted(pfadnummer(&anfrage, 2));
    match oder_500!(z.anwendung.karte_loeschen(id)) {
        Some(block) => seiten::umleitung(&format!("/lernblock/{block}/karten/")),
        None => seiten::nicht_gefunden(),
    }
}

#[derive(Template)]
#[template(path = "csv_import.html")]
struct ImportT {
    r: Rahmen,
    block_id: LernblockId,
    block_name: String,
    fehler: Vec<String>,
    importiert: usize,
}

pub async fn csv_import<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let id = LernblockId::from_trusted(pfadnummer(&anfrage, 2));
    let Some(e) = oder_500!(z.anwendung.lernblock(id)) else {
        return seiten::nicht_gefunden();
    };
    let (mut fehler, mut importiert) = (Vec::new(), 0);
    if ist_post(&anfrage) {
        let dateien = anfrage
            .extensions()
            .get::<Dateien>()
            .cloned()
            .unwrap_or_default();
        if let Some(inhalt) = dateien.datei("csv_file") {
            let kopfzeile = felder(&anfrage).wert("has_header") == "on";
            let Some(bericht) = oder_500!(z.anwendung.csv_importieren(id, inhalt, kopfzeile))
            else {
                return seiten::nicht_gefunden();
            };
            fehler = bericht.fehler;
            importiert = bericht.importiert;
        }
        if importiert > 0 && fehler.is_empty() {
            return seiten::umleitung(&format!("/lernblock/{id}/karten/"));
        }
    }
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| {
            ImportT {
                r,
                block_id: id,
                block_name: e.block.name,
                fehler,
                importiert,
            }
            .render()
        })
        .await
}

// --- Bücher --------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "buecher.html")]
struct BuecherT {
    r: Rahmen,
    buecher: Vec<Buchansicht>,
    ohne_buch: usize,
}

pub async fn buecher<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let (buecher, ohne_buch) = oder_500!(z.anwendung.buecherliste());
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_meldungen()
        .zeigen(|r| {
            BuecherT {
                r,
                buecher,
                ohne_buch,
            }
            .render()
        })
        .await
}

#[derive(Template)]
#[template(path = "buch_form.html")]
struct BuchformT {
    r: Rahmen,
    aktion: &'static str,
    id: Option<LehrwerkId>,
    d: Buchformular,
    schulfaecher: Vec<Schulfach>,
    jahrgangsstufen: Vec<Jahrgangsstufe>,
}

fn buchformular(anfrage: &Request) -> Buchformular {
    let f = felder(anfrage);
    Buchformular {
        name: f.wert("name").to_string(),
        band: f.wert("band").to_string(),
        verlag: f.wert("verlag").to_string(),
        schulfach: f.wert("schulfach").to_string(),
        jahrgangsstufe: f.wert("jahrgangsstufe").to_string(),
    }
}

/// Neu anlegen (`ziel = None`) oder bearbeiten; Fehler als Meldung und das Formular erneut.
async fn buch_formular<B: Bestaende, U: Umwelt>(
    z: Zustand<B, U>,
    anfrage: Request,
    ziel: Option<LehrwerkId>,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let alt = match ziel {
        Some(id) => match oder_500!(z.anwendung.buch(id)) {
            Some(b) => Some(b),
            None => return seiten::nicht_gefunden(),
        },
        None => None,
    };
    let mut daten = Sitzungsdaten::von(&a);
    if ist_post(&anfrage) {
        let f = buchformular(&anfrage);
        match oder_500!(z.anwendung.buch_speichern(ziel, &f)) {
            Ok(id) => {
                let text = match ziel {
                    Some(_) => "Buch gespeichert.".to_string(),
                    None => {
                        let name = oder_500!(z.anwendung.buch(id))
                            .map(|b| b.lehrwerk.anzeige())
                            .unwrap_or_default();
                        format!("Buch „{name}“ angelegt.")
                    }
                };
                daten.melden("success", text);
                return umleiten(&z, &a, &mut daten, &format!("/buecher/{id}/")).await;
            }
            Err(text) => daten.melden("error", text),
        }
    }
    let d = alt.map_or_else(Buchformular::default, |b| Buchformular {
        name: b.lehrwerk.name,
        band: b.lehrwerk.band,
        verlag: b.verlag,
        schulfach: b
            .lehrwerk
            .schulfach
            .map(|s| s.to_string())
            .unwrap_or_default(),
        jahrgangsstufe: b
            .lehrwerk
            .jahrgangsstufe
            .map(|s| s.to_string())
            .unwrap_or_default(),
    });
    let schulfaecher = oder_500!(z.anwendung.schulfaecher());
    let jahrgangsstufen = oder_500!(z.anwendung.jahrgangsstufen());
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_daten(daten)
        .zeigen(|r| {
            BuchformT {
                r,
                aktion: if ziel.is_some() {
                    "Speichern"
                } else {
                    "Anlegen"
                },
                id: ziel,
                d,
                schulfaecher,
                jahrgangsstufen,
            }
            .render()
        })
        .await
}

pub async fn buch_neu<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    buch_formular(z, anfrage, None).await
}

pub async fn buch_bearbeiten<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let id = LehrwerkId::from_trusted(pfadnummer(&anfrage, 2));
    buch_formular(z, anfrage, Some(id)).await
}

#[derive(Template)]
#[template(path = "buch_detail.html")]
struct BuchT {
    r: Rahmen,
    id: LehrwerkId,
    titel: String,
    b: Buchansicht,
    kapitel: Vec<Kapitelansicht>,
}

pub async fn buch_detail<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let id = LehrwerkId::from_trusted(pfadnummer(&anfrage, 2));
    let Some((b, kapitel)) = oder_500!(z.anwendung.buchseite(id)) else {
        return seiten::nicht_gefunden();
    };
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_meldungen()
        .zeigen(|r| {
            BuchT {
                r,
                id,
                titel: b.buch.lehrwerk.anzeige(),
                b,
                kapitel,
            }
            .render()
        })
        .await
}

pub async fn buch_loeschen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    if !ist_post(&anfrage) {
        return seiten::nur_post();
    }
    let id = LehrwerkId::from_trusted(pfadnummer(&anfrage, 2));
    let mut daten = Sitzungsdaten::von(&a);
    match oder_500!(z.anwendung.buch_loeschen(id)) {
        None => seiten::nicht_gefunden(),
        Some(Ok(name)) => {
            daten.melden("success", format!("Buch „{name}“ gelöscht."));
            umleiten(&z, &a, &mut daten, "/buecher/").await
        }
        Some(Err(text)) => {
            daten.melden("error", text);
            umleiten(&z, &a, &mut daten, &format!("/buecher/{id}/")).await
        }
    }
}

// --- Kapitel -------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "kapitel_form.html")]
struct KapitelformT {
    r: Rahmen,
    aktion: &'static str,
    buch_id: LehrwerkId,
    buch_name: String,
    kapitel_id: Option<EinheitId>,
    name: String,
    beschreibung: String,
    reihenfolge: i64,
}

fn kapitelformular(anfrage: &Request) -> Kapitelformular {
    let f = felder(anfrage);
    Kapitelformular {
        name: f.wert("name").to_string(),
        beschreibung: f.wert("beschreibung").to_string(),
        reihenfolge: f.wert("reihenfolge").to_string(),
    }
}

async fn kapitel_formular<B: Bestaende, U: Umwelt>(
    z: Zustand<B, U>,
    anfrage: Request,
    buch: LehrwerkId,
    alt: Option<Kapitel>,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let Some(b) = oder_500!(z.anwendung.buch(buch)) else {
        return seiten::nicht_gefunden();
    };
    let ziel = alt.as_ref().map(|k| k.einheit.id);
    let mut daten = Sitzungsdaten::von(&a);
    if ist_post(&anfrage) {
        let f = kapitelformular(&anfrage);
        match oder_500!(z.anwendung.kapitel_speichern(buch, ziel, &f)) {
            Ok(name) => {
                daten.melden("success", format!("Kapitel „{name}“ gespeichert."));
                return umleiten(&z, &a, &mut daten, &format!("/buecher/{buch}/")).await;
            }
            Err(text) => daten.melden("error", text),
        }
    }
    let reihenfolge = match &alt {
        Some(k) => k.einheit.reihenfolge,
        None => {
            let n = oder_500!(z.anwendung.kapitel_des_buchs(buch)).len();
            i64::try_from(n).unwrap_or(0) + 1
        }
    };
    let (name, beschreibung) =
        alt.map_or_else(Default::default, |k| (k.einheit.name, k.beschreibung));
    Seite::neu(&z, &anfrage, &a, "mehr")
        .mit_daten(daten)
        .zeigen(|r| {
            KapitelformT {
                r,
                aktion: if ziel.is_some() {
                    "Speichern"
                } else {
                    "Anlegen"
                },
                buch_id: buch,
                buch_name: b.lehrwerk.anzeige(),
                kapitel_id: ziel,
                name,
                beschreibung,
                reihenfolge,
            }
            .render()
        })
        .await
}

pub async fn kapitel_neu<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let buch = LehrwerkId::from_trusted(pfadnummer(&anfrage, 2));
    kapitel_formular(z, anfrage, buch, None).await
}

pub async fn kapitel_bearbeiten<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let _a = oder_antwort!(mitarbeiter(&anfrage));
    let id = EinheitId::from_trusted(pfadnummer(&anfrage, 2));
    let Some(k) = oder_500!(z.anwendung.kapitel(id)) else {
        return seiten::nicht_gefunden();
    };
    let buch = k.einheit.lehrwerk;
    kapitel_formular(z, anfrage, buch, Some(k)).await
}

pub async fn kapitel_loeschen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    if !ist_post(&anfrage) {
        return seiten::nur_post();
    }
    let id = EinheitId::from_trusted(pfadnummer(&anfrage, 2));
    let mut daten = Sitzungsdaten::von(&a);
    let Some((buch, ergebnis)) = oder_500!(z.anwendung.kapitel_loeschen(id)) else {
        return seiten::nicht_gefunden();
    };
    match ergebnis {
        Ok(name) => daten.melden("success", format!("Kapitel „{name}“ gelöscht.")),
        Err(text) => daten.melden("error", text),
    }
    umleiten(&z, &a, &mut daten, &format!("/buecher/{buch}/")).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncatewords_wie_django() {
        assert_eq!(wortgrenze("a b c", 2), "a b …");
        assert_eq!(wortgrenze("a  b", 2), "a  b");
    }
}
