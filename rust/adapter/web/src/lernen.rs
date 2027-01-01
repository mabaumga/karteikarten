//! Paket 5b der Welle 5 (KK-36): Lernen und Kombiniert: Blockseite, Kartenauswahl, Moduswahl,
//! Abfragen (klassisch, rückwärts, Multiple Choice, Tippen), kombiniertes Lernen, Zurücksetzen,
//! Tipp-Antwort und Offline-Seite. Verhalten wie `lernblock_detail`, `kartenauswahl`,
//! `kartenauswahl_aufheben`, `modus_waehlen`, `lernen_*`, `karten_zuruecksetzen*`,
//! `karte_tippen_antwort` und `lernen_offline` in `views.py`.

use askama::Template;
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use karteikarten_domain::anwendung::lernen::{Abfrage, Abfragekarte, Kombiniert};
use karteikarten_domain::id::{KarteId, LernblockId};
use karteikarten_domain::lernmodus::Lernmodus;
use karteikarten_domain::ports::{Bestaende, Test, Umwelt};
use karteikarten_domain::statistik;
use serde_json::json;

use crate::ansicht::fachklasse;
use crate::format;
use crate::rahmen::{
    Rahmen, Seite, Sitzungsdaten, abfrage, angemeldet, felder, pfadnummer, umleiten, zahl,
};
use crate::{Felder, Routen, Zustand, seiten};

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    vec![
        ("/lernblock/{block}/", any(blockseite::<B, U>)),
        ("/lernblock/{block}/auswahl/", any(kartenauswahl::<B, U>)),
        (
            "/lernblock/{block}/auswahl/aufheben/",
            any(auswahl_aufheben::<B, U>),
        ),
        ("/lernblock/{block}/modus/", any(modus_waehlen::<B, U>)),
        ("/lernblock/{block}/lernen/", any(lernen_starten::<B, U>)),
        (
            "/lernblock/{block}/lernen/klassisch/",
            any(|z, a| block_lernen(z, a, Lernmodus::Klassisch)),
        ),
        (
            "/lernblock/{block}/lernen/rueckwaerts/",
            any(|z, a| block_lernen(z, a, Lernmodus::Rueckwaerts)),
        ),
        (
            "/lernblock/{block}/lernen/multiple-choice/",
            any(|z, a| block_lernen(z, a, Lernmodus::MultipleChoice)),
        ),
        (
            "/lernblock/{block}/lernen/tippen/",
            any(|z, a| block_lernen(z, a, Lernmodus::Tippen)),
        ),
        (
            "/lernblock/{block}/lernen/zuruecksetzen/",
            any(block_zuruecksetzen::<B, U>),
        ),
        (
            "/lernen/kombiniert/auswahl/",
            any(kombiniert_auswahl::<B, U>),
        ),
        ("/lernen/alles/", any(lernen_alles::<B, U>)),
        (
            "/lernen/kombiniert/",
            any(|z, a| kombiniert_lernen(z, a, Lernmodus::Klassisch)),
        ),
        (
            "/lernen/kombiniert/multiple-choice/",
            any(|z, a| kombiniert_lernen(z, a, Lernmodus::MultipleChoice)),
        ),
        (
            "/lernen/kombiniert/tippen/",
            any(|z, a| kombiniert_lernen(z, a, Lernmodus::Tippen)),
        ),
        (
            "/lernen/kombiniert/zuruecksetzen/",
            any(kombiniert_zuruecksetzen::<B, U>),
        ),
        ("/api/karte/{karte}/tippen/", any(tippen_antwort::<B, U>)),
        ("/lernen/offline/", any(offline::<B, U>)),
    ]
}

// --- Gemeinsames -----------------------------------------------------------------------------

/// Der Block im Pfad `/lernblock/<nummer>/…`.
fn block_im_pfad(anfrage: &Request) -> LernblockId {
    LernblockId::from_trusted(pfadnummer(anfrage, 2))
}

/// Der letzte Wert eines Feldes (`QueryDict.get`), sonst leer.
fn letzter<'a>(f: &'a Felder, name: &str) -> &'a str {
    f.alle(name).last().copied().unwrap_or("")
}

fn modus_pfad(m: Lernmodus) -> &'static str {
    match m {
        Lernmodus::Klassisch => "klassisch",
        Lernmodus::Tippen => "tippen",
        Lernmodus::Rueckwaerts => "rueckwaerts",
        Lernmodus::MultipleChoice => "multiple-choice",
    }
}

fn kombiniert_pfad(m: Lernmodus) -> &'static str {
    match m {
        Lernmodus::Tippen => "/lernen/kombiniert/tippen/",
        Lernmodus::MultipleChoice => "/lernen/kombiniert/multiple-choice/",
        Lernmodus::Klassisch | Lernmodus::Rueckwaerts => "/lernen/kombiniert/",
    }
}

fn modus_symbol(m: Lernmodus) -> &'static str {
    match m {
        Lernmodus::Klassisch => "bi-book",
        Lernmodus::Tippen => "bi-keyboard",
        Lernmodus::Rueckwaerts => "bi-arrow-left-right",
        Lernmodus::MultipleChoice => "bi-ui-radios",
    }
}

fn modus_erklaerung(m: Lernmodus) -> &'static str {
    match m {
        Lernmodus::Klassisch => "Umdrehen und selbst einschaetzen",
        Lernmodus::Tippen => "Antwort schreiben, die App prueft",
        Lernmodus::Rueckwaerts => "Von der Bedeutung zum Wort",
        Lernmodus::MultipleChoice => "Aus vier Antworten waehlen",
    }
}

/// Die per `?bloecke=` genannten Blöcke (nur Ziffern, Rest wird übergangen).
fn genannte_bloecke(text: &str) -> Vec<LernblockId> {
    text.split(',')
        .filter_map(zahl)
        .map(LernblockId::from_trusted)
        .collect()
}

// --- Blockseite ------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "lernblock_detail.html")]
struct BlockseiteT {
    r: Rahmen,
    id: LernblockId,
    name: String,
    fachklasse: &'static str,
    kuerzel: String,
    buch: Option<String>,
    anzahl_karten: usize,
    faellig_auswahl: usize,
    ring_versatz: i64,
    zuletzt: Option<String>,
    modus_symbol: &'static str,
    modus_name: &'static str,
    auswahl_anzahl: Option<usize>,
}

pub async fn blockseite<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = block_im_pfad(&anfrage);
    let sitzung = Sitzungsdaten::von(&a).lernsitzung();
    let Some(b) = oder_500!(z.anwendung.blockseite(a.konto.benutzer.id, id, &sitzung)) else {
        return seiten::nicht_gefunden();
    };
    let marke = statistik::marke(
        &b.block.block.name,
        b.block
            .einordnung
            .schulfach
            .as_ref()
            .map(|f| f.name.as_str()),
    );
    let t = BlockseiteT {
        r: Rahmen::leer(),
        id,
        name: b.block.block.name.clone(),
        fachklasse: fachklasse(&marke),
        kuerzel: marke.kuerzel,
        buch: b.block.einordnung.lehrwerk.as_ref().map(|l| l.anzeige()),
        anzahl_karten: b.anzahl_karten,
        faellig_auswahl: b.faellig_auswahl,
        ring_versatz: b.ring_versatz,
        zuletzt: b
            .zuletzt_gelernt
            .map(|t| format::tag_monat(z.anwendung.lokaler_tag(t))),
        modus_symbol: modus_symbol(b.modus),
        modus_name: b.modus.name(),
        auswahl_anzahl: b.auswahl_anzahl,
    };
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .mit_meldungen()
        .zeigen(|r| BlockseiteT { r, ..t }.render())
        .await
}

// --- Kartenauswahl ---------------------------------------------------------------------------

struct ZeileV {
    id: i64,
    begriff: String,
    definition: String,
    suchtext: String,
    faellig: bool,
    falsch: usize,
    gewaehlt: bool,
}

struct GruppeV {
    stufe: u8,
    anzahl: usize,
    karten: Vec<ZeileV>,
}

#[derive(Template)]
#[template(path = "kartenauswahl.html")]
struct AuswahlT {
    r: Rahmen,
    id: LernblockId,
    name: String,
    gruppen: Vec<GruppeV>,
    tests: Vec<Test>,
    anzahl_problemkarten: usize,
    auswahl_aktiv: bool,
}

pub async fn kartenauswahl<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = block_im_pfad(&anfrage);
    let mut daten = Sitzungsdaten::von(&a);
    let mut sitzung = daten.lernsitzung();
    if anfrage.method() == Method::POST {
        let f = felder(&anfrage);
        let gewaehlt: Vec<KarteId> = f
            .alle("karten")
            .into_iter()
            .filter_map(zahl)
            .map(KarteId::from_trusted)
            .collect();
        let Some(ergebnis) = oder_500!(z.anwendung.kartenauswahl_setzen(
            id,
            &gewaehlt,
            &mut sitzung
        )) else {
            return seiten::nicht_gefunden();
        };
        use karteikarten_domain::abfrage::Auswahlergebnis as E;
        match ergebnis {
            E::KeineKarte => daten.melden("error", "Mindestens eine Karte auswaehlen."),
            E::Aufgehoben => {
                daten.melden(
                    "success",
                    "Auswahl aufgehoben — es wird wieder der ganze Block gelernt.",
                );
                daten.lernsitzung_setzen(&sitzung);
                return umleiten(&z, &a, &mut daten, &format!("/lernblock/{id}/")).await;
            }
            E::Gespeichert { gewaehlt, von } => {
                daten.melden(
                    "success",
                    format!("Auswahl gespeichert: {gewaehlt} von {von} Karten."),
                );
                daten.lernsitzung_setzen(&sitzung);
                return umleiten(&z, &a, &mut daten, &format!("/lernblock/{id}/")).await;
            }
        }
    }
    let nur_problem = abfrage(&anfrage).wert("nur") == "problem";
    let Some(k) =
        oder_500!(
            z.anwendung
                .kartenauswahl(a.konto.benutzer.id, id, nur_problem, &sitzung)
        )
    else {
        return seiten::nicht_gefunden();
    };
    let heute = z.anwendung.heute();
    let gruppen = k
        .gruppen
        .iter()
        .map(|g| GruppeV {
            stufe: g.stufe.get(),
            anzahl: g.karten.len(),
            karten: g
                .karten
                .iter()
                .map(|e| ZeileV {
                    id: e.karte.id.get(),
                    begriff: e.karte.begriff.clone(),
                    definition: e.karte.definition.clone(),
                    suchtext: format!(
                        "{} {}",
                        e.karte.begriff.to_lowercase(),
                        e.karte.definition.to_lowercase()
                    ),
                    faellig: e.stand.ist_faellig(heute),
                    falsch: e.falsch,
                    gewaehlt: e.gewaehlt,
                })
                .collect(),
        })
        .collect();
    let t = AuswahlT {
        r: Rahmen::leer(),
        id,
        name: k.block.block.name.clone(),
        gruppen,
        tests: k.tests,
        anzahl_problemkarten: k.anzahl_problemkarten,
        auswahl_aktiv: k.auswahl_anzahl.is_some(),
    };
    daten.lernsitzung_setzen(&sitzung);
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .mit_daten(daten)
        .zeigen(|r| AuswahlT { r, ..t }.render())
        .await
}

pub async fn auswahl_aufheben<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let id = block_im_pfad(&anfrage);
    let mut daten = Sitzungsdaten::von(&a);
    let mut sitzung = daten.lernsitzung();
    let Some(gab_es) = oder_500!(z.anwendung.kartenauswahl_aufheben(id, &mut sitzung)) else {
        return seiten::nicht_gefunden();
    };
    if gab_es {
        daten.melden("success", "Auswahl aufgehoben.");
        daten.lernsitzung_setzen(&sitzung);
    }
    umleiten(&z, &a, &mut daten, &format!("/lernblock/{id}/")).await
}

// --- Moduswahl und Start ---------------------------------------------------------------------

struct ModusV {
    schluessel: &'static str,
    name: &'static str,
    symbol: &'static str,
    moeglich: bool,
    gewaehlt: bool,
    hinweis: String,
}

#[derive(Template)]
#[template(path = "modus_waehlen.html")]
struct ModusT {
    r: Rahmen,
    id: LernblockId,
    modi: Vec<ModusV>,
}

pub async fn modus_waehlen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = block_im_pfad(&anfrage);
    let konto = a.konto.benutzer.id;
    if anfrage.method() == Method::POST {
        let f = felder(&anfrage);
        let Some(()) = oder_500!(z.anwendung.modus_waehlen(konto, id, letzter(&f, "modus"))) else {
            return seiten::nicht_gefunden();
        };
        return seiten::umleitung(&format!("/lernblock/{id}/"));
    }
    let Some((_, modi)) = oder_500!(z.anwendung.modusauswahl(konto, id)) else {
        return seiten::nicht_gefunden();
    };
    let modi = modi
        .iter()
        .map(|w| ModusV {
            schluessel: w.modus.schluessel(),
            name: w.modus.name(),
            symbol: modus_symbol(w.modus),
            moeglich: w.moeglich,
            gewaehlt: w.gewaehlt,
            hinweis: if w.moeglich {
                modus_erklaerung(w.modus).to_string()
            } else if w.modus.braucht_beide_richtungen() {
                "Dieser Block wird nur in eine Richtung gelernt".to_string()
            } else {
                format!("Braucht mindestens {} Karten", w.modus.mindestkarten())
            },
        })
        .collect();
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| ModusT { r, id, modi }.render())
        .await
}

pub async fn lernen_starten<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = block_im_pfad(&anfrage);
    let Some(modus) = oder_500!(z.anwendung.startmodus(a.konto.benutzer.id, id)) else {
        return seiten::nicht_gefunden();
    };
    seiten::umleitung(&format!("/lernblock/{id}/lernen/{}/", modus_pfad(modus)))
}

pub async fn lernen_alles<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let Some((modus, bloecke)) = oder_500!(z.anwendung.alles_lernen(a.konto.benutzer.id)) else {
        return seiten::umleitung("/meine-lernbloecke/");
    };
    let ids: Vec<String> = bloecke.iter().map(ToString::to_string).collect();
    seiten::umleitung(&format!(
        "{}?bloecke={}",
        kombiniert_pfad(modus),
        ids.join(",")
    ))
}

// --- Abfragen --------------------------------------------------------------------------------

struct KarteV {
    begriff: String,
    definition: String,
    beispiele: String,
    zusatz_label: String,
    zusatz_wert: String,
}

struct OptionV {
    text: String,
    korrekt: bool,
    karte_id: i64,
    buchstabe: String,
}

struct LeisteV {
    prozent: i64,
    erledigt: usize,
    gesamt: usize,
}

struct FortschrittV {
    name: String,
    sitzt: usize,
    anzahl: usize,
    prozent: i64,
}

/// Alles, was die Vorlagen einer Abfrage lesen (eine Struktur für alle Modi).
struct AbfrageV {
    karte: KarteV,
    stufe: u8,
    verbleibend: usize,
    leiste: LeisteV,
    bf: FortschrittV,
    optionen: Vec<OptionV>,
    quelle_name: String,
    abbrechen_url: String,
    modus: &'static str,
    antwort_url: String,
    tippen_url: String,
    /// Kombiniert: Adresse der nächsten Karte; sonst leer (Seite neu laden).
    weiter_url: String,
    auswahl_anzahl: Option<usize>,
    anzahl_karten: usize,
    kombiniert: bool,
    anzahl_bloecke: usize,
    /// Name des Blocks, aus dem die Karte stammt.
    karte_block: String,
    block_id: i64,
    bidirektional: bool,
    vorderseite_label: String,
    rueckseite_label: String,
    frage: String,
    gefragt_label: String,
    richtung: &'static str,
}

/// Woher die Abfrage kommt: ein Block (mit Auswahl) oder mehrere.
struct Quelle {
    name: String,
    abbrechen_url: String,
    auswahl_anzahl: Option<usize>,
    anzahl_karten: usize,
    /// Kombiniert: die Nummern der Blöcke (mit Komma) und ihre Anzahl.
    kombiniert: Option<(String, usize)>,
    bidirektional: bool,
    block_id: i64,
    vorderseite_label: String,
    rueckseite_label: String,
}

fn abfrage_v(k: &Abfragekarte, q: Quelle) -> AbfrageV {
    let weiter_url = q
        .kombiniert
        .as_ref()
        .map(|(ids, _)| format!("{}?bloecke={ids}", kombiniert_pfad(k.modus)))
        .unwrap_or_default();
    let optionen = k
        .optionen
        .iter()
        .enumerate()
        .map(|(i, o)| OptionV {
            text: o.text.clone(),
            korrekt: o.korrekt,
            karte_id: o.karte.get(),
            // Wie Djangos Vorlage: `forloop.counter|add:-1|make_list|first` ergibt die Ziffer
            // vor dem Buchstaben („0A“, „1B“ …), siehe Bericht.
            buchstabe: format!("{i}{}", ["A", "B", "C", "D"][i % 4]),
        })
        .collect();
    AbfrageV {
        karte: KarteV {
            begriff: k.karte.begriff.clone(),
            definition: k.karte.definition.clone(),
            beispiele: k.karte.beispiele.clone(),
            zusatz_label: k.karte.zusatz_label.clone(),
            zusatz_wert: k.karte.zusatz_wert.clone(),
        },
        stufe: k.stand.stufe.get(),
        verbleibend: k.verbleibend,
        leiste: LeisteV {
            prozent: k.fortschritt.prozent.clamp(0, 100),
            erledigt: k.fortschritt.erledigt,
            gesamt: k.fortschritt.gesamt,
        },
        bf: FortschrittV {
            name: k.herkunft.name.clone(),
            sitzt: k.blockfortschritt.sitzt,
            anzahl: k.blockfortschritt.anzahl,
            prozent: k.blockfortschritt.prozent.clamp(0, 100),
        },
        optionen,
        quelle_name: q.name,
        abbrechen_url: q.abbrechen_url,
        modus: k.modus.schluessel(),
        antwort_url: format!("/api/karte/{}/antwort/", k.karte.id),
        tippen_url: format!("/api/karte/{}/tippen/", k.karte.id),
        weiter_url,
        auswahl_anzahl: q.auswahl_anzahl,
        anzahl_karten: q.anzahl_karten,
        kombiniert: q.kombiniert.is_some(),
        anzahl_bloecke: q.kombiniert.map_or(0, |(_, n)| n),
        karte_block: k.herkunft.name.clone(),
        block_id: q.block_id,
        bidirektional: q.bidirektional,
        vorderseite_label: q.vorderseite_label,
        rueckseite_label: q.rueckseite_label,
        frage: k.frage.clone(),
        gefragt_label: k.gefragt_label.clone(),
        richtung: if k.rueckwaerts { "rueckwaerts" } else { "" },
    }
}

#[derive(Template)]
#[template(path = "lernen_karte.html")]
struct KarteT {
    r: Rahmen,
    a: AbfrageV,
}

#[derive(Template)]
#[template(path = "lernen_multiple_choice.html")]
struct McT {
    r: Rahmen,
    a: AbfrageV,
}

#[derive(Template)]
#[template(path = "lernen_tippen.html")]
struct TippenT {
    r: Rahmen,
    a: AbfrageV,
}

#[derive(Template)]
#[template(path = "lernen_kombiniert_karte.html")]
struct KombKarteT {
    r: Rahmen,
    a: AbfrageV,
}

#[derive(Template)]
#[template(path = "lernen_kombiniert_mc.html")]
struct KombMcT {
    r: Rahmen,
    a: AbfrageV,
}

#[derive(Template)]
#[template(path = "lernen_fertig.html")]
struct FertigT {
    r: Rahmen,
    quelle_name: String,
    abbrechen_url: String,
    zuruecksetzen_url: String,
    fehler: &'static str,
    modus: &'static str,
    auswahl_anzahl: Option<usize>,
    anzahl_karten: usize,
}

#[derive(Template)]
#[template(path = "lernen_kombiniert_fertig.html")]
struct KombFertigT {
    r: Rahmen,
    bloecke: Vec<String>,
    block_ids: String,
    modus: &'static str,
    fehler: &'static str,
}

/// Die Abfrage eines Blocks in einem Modus (`lernen_klassisch` usw.).
async fn block_lernen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
    modus: Lernmodus,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = block_im_pfad(&anfrage);
    let rueckwaerts =
        modus == Lernmodus::Tippen && abfrage(&anfrage).wert("richtung") == "rueckwaerts";
    let mut daten = Sitzungsdaten::von(&a);
    let mut sitzung = daten.lernsitzung();
    let Some(b) = oder_500!(z.anwendung.block_abfragen(
        a.konto.benutzer.id,
        id,
        modus,
        rueckwaerts,
        &mut sitzung
    )) else {
        return seiten::nicht_gefunden();
    };
    daten.lernsitzung_setzen(&sitzung);
    // Die Seiten zeigen keine Meldungen: sie bleiben für die nächste Seite liegen.
    oder_antwort!(daten.speichern(&z, &a).await);
    let name = b.block.block.name.clone();
    let abbrechen_url = format!("/lernblock/{id}/");
    let auswahl_anzahl = sitzung.auswahl(id).map(std::collections::BTreeSet::len);
    let fertig = |fehler: &'static str, auswahl: Option<usize>| FertigT {
        r: Rahmen::leer(),
        quelle_name: name.clone(),
        abbrechen_url: abbrechen_url.clone(),
        zuruecksetzen_url: format!("/lernblock/{id}/lernen/zuruecksetzen/"),
        fehler,
        modus: modus.schluessel(),
        auswahl_anzahl: auswahl,
        anzahl_karten: b.anzahl_karten,
    };
    let seite = Seite::neu(&z, &anfrage, &a, "");
    match &b.abfrage {
        Abfrage::NurBeidseitig => seiten::umleitung(&abbrechen_url),
        Abfrage::ZuWenigKarten => {
            let t = fertig("Mindestens 4 Karten für Multiple Choice benötigt.", None);
            seite.zeigen(|r| FertigT { r, ..t }.render()).await
        }
        Abfrage::Fertig => {
            let t = fertig("", auswahl_anzahl);
            seite.zeigen(|r| FertigT { r, ..t }.render()).await
        }
        Abfrage::Karte(k) => {
            let v = abfrage_v(
                k,
                Quelle {
                    name: name.clone(),
                    abbrechen_url: abbrechen_url.clone(),
                    auswahl_anzahl,
                    anzahl_karten: b.anzahl_karten,
                    kombiniert: None,
                    bidirektional: b.block.block.bidirektional,
                    block_id: id.get(),
                    vorderseite_label: b.block.block.vorderseite_label().to_string(),
                    rueckseite_label: b.block.block.rueckseite_label().to_string(),
                },
            );
            match modus {
                Lernmodus::MultipleChoice => seite.zeigen(|r| McT { r, a: v }.render()).await,
                Lernmodus::Tippen => seite.zeigen(|r| TippenT { r, a: v }.render()).await,
                Lernmodus::Klassisch | Lernmodus::Rueckwaerts => {
                    seite.zeigen(|r| KarteT { r, a: v }.render()).await
                }
            }
        }
    }
}

/// Die Abfrage über mehrere Blöcke (`lernen_kombiniert`, `…_mc`, `…_tippen`).
async fn kombiniert_lernen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
    modus: Lernmodus,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let genannt = genannte_bloecke(abfrage(&anfrage).wert("bloecke"));
    let mut daten = Sitzungsdaten::von(&a);
    let mut sitzung = daten.lernsitzung();
    let ergebnis = oder_500!(z.anwendung.kombiniert_abfragen(
        a.konto.benutzer.id,
        &genannt,
        modus,
        &mut sitzung
    ));
    let Kombiniert::Abfrage {
        bloecke,
        block_ids,
        abfrage: ab,
    } = ergebnis
    else {
        return seiten::umleitung("/lernen/kombiniert/auswahl/");
    };
    daten.lernsitzung_setzen(&sitzung);
    oder_antwort!(daten.speichern(&z, &a).await);
    let seite = Seite::neu(&z, &anfrage, &a, "");
    let fertig = |fehler: &'static str, modus: &'static str| KombFertigT {
        r: Rahmen::leer(),
        bloecke: bloecke.iter().map(|e| e.block.name.clone()).collect(),
        block_ids: block_ids.clone(),
        modus,
        fehler,
    };
    match ab {
        Abfrage::ZuWenigKarten => {
            let t = fertig(
                "Mindestens 4 Karten insgesamt fuer Multiple Choice benoetigt.",
                "multiple_choice",
            );
            seite.zeigen(|r| KombFertigT { r, ..t }.render()).await
        }
        Abfrage::Fertig | Abfrage::NurBeidseitig => {
            let t = fertig("", modus.schluessel());
            seite.zeigen(|r| KombFertigT { r, ..t }.render()).await
        }
        Abfrage::Karte(k) => {
            let v = abfrage_v(
                &k,
                Quelle {
                    name: String::new(),
                    abbrechen_url: "/lernen/kombiniert/auswahl/".to_string(),
                    auswahl_anzahl: None,
                    anzahl_karten: 0,
                    kombiniert: Some((block_ids.clone(), bloecke.len())),
                    bidirektional: false,
                    block_id: 0,
                    vorderseite_label: String::new(),
                    rueckseite_label: String::new(),
                },
            );
            match modus {
                Lernmodus::MultipleChoice => seite.zeigen(|r| KombMcT { r, a: v }.render()).await,
                Lernmodus::Tippen => seite.zeigen(|r| TippenT { r, a: v }.render()).await,
                Lernmodus::Klassisch | Lernmodus::Rueckwaerts => {
                    seite.zeigen(|r| KombKarteT { r, a: v }.render()).await
                }
            }
        }
    }
}

// --- Zurücksetzen ----------------------------------------------------------------------------

pub async fn block_zuruecksetzen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let id = block_im_pfad(&anfrage);
    let sitzung = Sitzungsdaten::von(&a).lernsitzung();
    let Some(()) = oder_500!(
        z.anwendung
            .block_zuruecksetzen(a.konto.benutzer.id, id, &sitzung)
    ) else {
        return seiten::nicht_gefunden();
    };
    let f = felder(&anfrage);
    let modus = match f.alle("modus").last().copied().unwrap_or("klassisch") {
        "rueckwaerts" => "rueckwaerts",
        "multiple_choice" => "multiple-choice",
        "tippen" => "tippen",
        _ => "klassisch",
    };
    seiten::umleitung(&format!("/lernblock/{id}/lernen/{modus}/"))
}

pub async fn kombiniert_zuruecksetzen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let f = felder(&anfrage);
    let genannt = genannte_bloecke(letzter(&f, "bloecke"));
    oder_500!(
        z.anwendung
            .kombiniert_zuruecksetzen(a.konto.benutzer.id, &genannt)
    );
    let modus = match f.alle("modus").last().copied().unwrap_or("klassisch") {
        "multiple_choice" => Lernmodus::MultipleChoice,
        "tippen" => Lernmodus::Tippen,
        _ => Lernmodus::Klassisch,
    };
    let ids: Vec<String> = genannt.iter().map(ToString::to_string).collect();
    seiten::umleitung(&format!(
        "{}?bloecke={}",
        kombiniert_pfad(modus),
        ids.join(",")
    ))
}

// --- Blockauswahl für „Alles zusammen“ -------------------------------------------------------

struct KombBlockV {
    id: LernblockId,
    name: String,
    faellig: usize,
    anzahl: usize,
}

#[derive(Template)]
#[template(path = "lernen_kombiniert_auswahl.html")]
struct KombAuswahlT {
    r: Rahmen,
    bloecke: Vec<KombBlockV>,
    total_faellig: usize,
    modus_url: &'static str,
    modus_name: &'static str,
}

pub async fn kombiniert_auswahl<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let s = oder_500!(z.anwendung.startseite(a.konto.benutzer.id, None));
    let bloecke = s
        .bloecke
        .iter()
        .map(|b| KombBlockV {
            id: b.block.block.id,
            name: b.block.block.name.clone(),
            faellig: b.faellig,
            anzahl: b.anzahl,
        })
        .collect();
    let t = KombAuswahlT {
        r: Rahmen::leer(),
        bloecke,
        total_faellig: s.total_faellig,
        modus_url: kombiniert_pfad(s.modus),
        modus_name: s.modus.name(),
    };
    Seite::neu(&z, &anfrage, &a, "bloecke")
        .zeigen(|r| KombAuswahlT { r, ..t }.render())
        .await
}

// --- Tipp-Antwort ----------------------------------------------------------------------------

/// `POST /api/karte/<id>/tippen/` (`karte_tippen_antwort`): die Eingabe serverseitig prüfen und
/// verbuchen; die Lösung kommt erst mit der Antwort in den Browser.
pub async fn tippen_antwort<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let karte = KarteId::from_trusted(pfadnummer(&anfrage, 3));
    let f = felder(&anfrage);
    let Some(t) = oder_500!(z.anwendung.tipp_antwort(
        a.konto.benutzer.id,
        karte,
        letzter(&f, "eingabe"),
        letzter(&f, "richtung") == "rueckwaerts",
    )) else {
        return seiten::nicht_gefunden();
    };
    let koerper = json!({
        "success": true,
        "ergebnis": t.ergebnis.schluessel(),
        "richtig": t.richtig,
        "loesung": t.loesung,
        "neues_fach": t.stand.stufe.get(),
        "naechste_wiederholung": t.stand.naechste_wiederholung.format("%Y-%m-%d").to_string(),
    });
    (
        StatusCode::OK,
        [(header::CONTENT_TYPE, "application/json")],
        koerper.to_string(),
    )
        .into_response()
}

// --- Offline-Seite ---------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "lernen_offline.html")]
struct OfflineT {
    r: Rahmen,
    bloecke_json: String,
}

/// JSON wie Djangos `json_script`: `<`, `>` und `&` als Unicode-Zeichen, damit der Text nie das
/// Skript-Element beendet.
fn json_fuer_html(roh: &str) -> String {
    roh.replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
}

pub async fn offline<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let liste = oder_500!(z.anwendung.offline_bloecke(a.konto.benutzer.id));
    let teile: Vec<String> = liste
        .iter()
        .map(|b| {
            format!(
                "{{\"id\": {}, \"name\": {}, \"karten_anzahl\": {}}}",
                b.id,
                serde_json::to_string(&b.name).unwrap_or_else(|_| "\"\"".into()),
                b.karten_anzahl
            )
        })
        .collect();
    let t = OfflineT {
        r: Rahmen::leer(),
        bloecke_json: json_fuer_html(&format!("[{}]", teile.join(", "))),
    };
    Seite::neu(&z, &anfrage, &a, "mehr")
        .zeigen(|r| OfflineT { r, ..t }.render())
        .await
}
