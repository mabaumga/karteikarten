//! Paket 5c der Welle 5 (KK-36): Übungssets (Tests): Liste, Anlegen, Bearbeiten, Löschen, Seite,
//! Lernen, Zurücksetzen, Fortschritt, Karten übernehmen und herausnehmen. Verhalten wie
//! `test_liste` bis `test_fortschritt` in `views.py`; ein fremder Test ist 404.

use askama::Template;
use axum::extract::{Request, State};
use axum::http::Method;
use axum::response::Response;
use axum::routing::any;
use karteikarten_domain::anwendung::lernen::{Abfrage, Abfragekarte, Testabfrage};
use karteikarten_domain::anwendung::uebungssets::{
    Testeintrag, Testpflege, Testseite, Uebernahme, Ziel,
};
use karteikarten_domain::id::{BenutzerId, KarteId, LernblockId, TestId};
use karteikarten_domain::lernmodus::Lernmodus;
use karteikarten_domain::ports::{Bestaende, Test, Umwelt};
use karteikarten_domain::statistik::Problemkarte;

use crate::ansicht::Kennzahlen;
use crate::format;
use crate::rahmen::{Rahmen, Seite, Sitzungsdaten, angemeldet, felder, pfadnummer, umleiten, zahl};
use crate::{Angemeldet, Routen, Zustand, seiten};

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    vec![
        ("/tests/", any(test_liste::<B, U>)),
        ("/tests/neu/", any(test_anlegen::<B, U>)),
        ("/tests/{test}/", any(test_detail::<B, U>)),
        ("/tests/{test}/bearbeiten/", any(test_bearbeiten::<B, U>)),
        ("/tests/{test}/loeschen/", any(test_loeschen::<B, U>)),
        ("/tests/{test}/lernen/", any(test_lernen::<B, U>)),
        (
            "/tests/{test}/lernen/{modus}/",
            any(test_lernen_modus::<B, U>),
        ),
        (
            "/tests/{test}/zuruecksetzen/",
            any(test_zuruecksetzen::<B, U>),
        ),
        ("/tests/{test}/fortschritt/", any(test_fortschritt::<B, U>)),
        (
            "/tests/{test}/karte/{karte}/entfernen/",
            any(test_karte_entfernen::<B, U>),
        ),
        (
            "/lernblock/{block}/in-test/",
            any(karten_uebernehmen::<B, U>),
        ),
    ]
}

fn test_nummer(anfrage: &Request) -> TestId {
    TestId::from_trusted(pfadnummer(anfrage, 2))
}

/// Das Pfadstück an Stelle `stelle` als Text (der Modus in `/tests/<n>/lernen/<modus>/`).
fn pfadteil(anfrage: &Request, stelle: usize) -> String {
    anfrage
        .uri()
        .path()
        .split('/')
        .nth(stelle)
        .unwrap_or_default()
        .to_string()
}

fn konto(a: &Angemeldet) -> BenutzerId {
    a.konto.benutzer.id
}

// --- Liste ---------------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "test_liste.html")]
struct ListeT {
    r: Rahmen,
    eintraege: Vec<Testeintrag>,
}

async fn test_liste<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let eintraege = oder_500!(z.anwendung.testliste(konto(&a)));
    Seite::neu(&z, &anfrage, &a, "")
        .mit_meldungen()
        .zeigen(|r| ListeT { r, eintraege }.render())
        .await
}

// --- Anlegen und Bearbeiten ----------------------------------------------------------------

#[derive(Template)]
#[template(path = "test_form.html")]
struct FormT {
    r: Rahmen,
    aktion: &'static str,
    test: Option<Test>,
    name: String,
    beschreibung: String,
}

fn fehlertext(p: &Testpflege) -> Option<String> {
    match p {
        Testpflege::Gespeichert(_) => None,
        Testpflege::OhneNamen => Some("Der Test braucht einen Namen.".to_string()),
        Testpflege::NameVergeben(n) => Some(format!("„{n}“ gibt es schon.")),
    }
}

async fn formular_zeigen<B: Bestaende, U: Umwelt>(
    seite: Seite<'_, B, U>,
    daten: Sitzungsdaten,
    aktion: &'static str,
    test: Option<Test>,
) -> Response {
    let name = test.as_ref().map(|t| t.name.clone()).unwrap_or_default();
    let beschreibung = test
        .as_ref()
        .map(|t| t.beschreibung.clone())
        .unwrap_or_default();
    seite
        .mit_daten(daten)
        .zeigen(|r| {
            FormT {
                r,
                aktion,
                test,
                name,
                beschreibung,
            }
            .render()
        })
        .await
}

async fn test_anlegen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let mut daten = Sitzungsdaten::von(&a);
    if anfrage.method() == Method::POST {
        let f = felder(&anfrage);
        let p = oder_500!(z.anwendung.test_anlegen(
            konto(&a),
            f.wert("name"),
            f.wert("beschreibung")
        ));
        match (&p, fehlertext(&p)) {
            (Testpflege::Gespeichert(id), _) => {
                daten.melden(
                    "success",
                    "Test angelegt. Jetzt Karten aus einem Lernblock übernehmen.",
                );
                return umleiten(&z, &a, &mut daten, &format!("/tests/{id}/")).await;
            }
            (_, Some(text)) => daten.melden("error", text),
            _ => {}
        }
    }
    formular_zeigen(Seite::neu(&z, &anfrage, &a, ""), daten, "Anlegen", None).await
}

async fn test_bearbeiten<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = test_nummer(&anfrage);
    let Some(test) = oder_500!(z.anwendung.eigener_test(konto(&a), id)) else {
        return seiten::nicht_gefunden();
    };
    let mut daten = Sitzungsdaten::von(&a);
    if anfrage.method() == Method::POST {
        let f = felder(&anfrage);
        let Some(p) = oder_500!(z.anwendung.test_aendern(
            konto(&a),
            id,
            f.wert("name"),
            f.wert("beschreibung")
        )) else {
            return seiten::nicht_gefunden();
        };
        match (&p, fehlertext(&p)) {
            (Testpflege::Gespeichert(id), _) => {
                return umleiten(&z, &a, &mut daten, &format!("/tests/{id}/")).await;
            }
            (_, Some(text)) => daten.melden("error", text),
            _ => {}
        }
    }
    formular_zeigen(
        Seite::neu(&z, &anfrage, &a, ""),
        daten,
        "Speichern",
        Some(test),
    )
    .await
}

async fn test_loeschen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let Some(name) = oder_500!(z.anwendung.test_loeschen(konto(&a), test_nummer(&anfrage))) else {
        return seiten::nicht_gefunden();
    };
    let mut daten = Sitzungsdaten::von(&a);
    daten.melden(
        "success",
        format!("Test „{name}“ gelöscht. Die Karten selbst bleiben."),
    );
    umleiten(&z, &a, &mut daten, "/tests/").await
}

// --- Seite eines Tests ---------------------------------------------------------------------

#[derive(Template)]
#[template(path = "test_detail.html")]
struct DetailT {
    r: Rahmen,
    s: Testseite,
    modus_name: &'static str,
}

async fn test_detail<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let Some(s) = oder_500!(z.anwendung.testseite(konto(&a), test_nummer(&anfrage))) else {
        return seiten::nicht_gefunden();
    };
    let modus_name = s.modus.name();
    Seite::neu(&z, &anfrage, &a, "")
        .mit_meldungen()
        .zeigen(|r| DetailT { r, s, modus_name }.render())
        .await
}

// --- Karten übernehmen und herausnehmen ----------------------------------------------------

async fn karten_uebernehmen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let block = LernblockId::from_trusted(pfadnummer(&anfrage, 2));
    let f = felder(&anfrage);
    let karten: Vec<KarteId> = f
        .alle("karten")
        .into_iter()
        .filter_map(zahl)
        .map(KarteId::from_trusted)
        .collect();
    let ziel = match f.wert("test") {
        "neu" => Ziel::Neu(f.wert("neuer_name").to_string()),
        andere => zahl(andere).map_or(Ziel::Ungueltig, |n| {
            Ziel::Vorhanden(TestId::from_trusted(n))
        }),
    };
    let auswahl = format!("/lernblock/{block}/auswahl/");
    let mut daten = Sitzungsdaten::von(&a);
    match oder_500!(
        z.anwendung
            .karten_uebernehmen(konto(&a), block, &karten, ziel)
    ) {
        Uebernahme::NichtGefunden => seiten::nicht_gefunden(),
        Uebernahme::KeineKarten => {
            daten.melden("error", "Keine Karten ausgewählt.");
            umleiten(&z, &a, &mut daten, &auswahl).await
        }
        Uebernahme::OhneNamen => {
            daten.melden("error", "Der neue Test braucht einen Namen.");
            umleiten(&z, &a, &mut daten, &auswahl).await
        }
        Uebernahme::Uebernommen { test, name, dazu } => {
            let text = if dazu > 0 {
                format!("{dazu} Karten zu „{name}“ hinzugefügt.")
            } else {
                format!("Alle gewählten Karten waren schon in „{name}“.")
            };
            daten.melden("success", text);
            umleiten(&z, &a, &mut daten, &format!("/tests/{test}/")).await
        }
    }
}

async fn test_karte_entfernen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let id = test_nummer(&anfrage);
    let karte = KarteId::from_trusted(pfadnummer(&anfrage, 4));
    if oder_500!(z.anwendung.karte_herausnehmen(konto(&a), id, karte)).is_none() {
        return seiten::nicht_gefunden();
    }
    seiten::umleitung(&format!("/tests/{id}/"))
}

// --- Abfrage -------------------------------------------------------------------------------

async fn test_lernen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = test_nummer(&anfrage);
    let Some(modus) = oder_500!(z.anwendung.test_startmodus(konto(&a), id)) else {
        return seiten::nicht_gefunden();
    };
    seiten::umleitung(&format!("/tests/{id}/lernen/{}/", modus.schluessel()))
}

#[derive(Template)]
#[template(path = "test_lernen_fertig.html")]
struct FertigT {
    r: Rahmen,
    quelle_name: String,
    abbrechen_url: String,
    zuruecksetzen_url: String,
    modus: &'static str,
    fehler: Option<&'static str>,
}

#[derive(Template)]
#[template(path = "test_lernen_karte.html")]
struct KarteT {
    r: Rahmen,
    a: Abfragekarte,
    quelle_name: String,
    abbrechen_url: String,
    rueckwaerts: bool,
    prozent: i64,
    bprozent: i64,
}

struct Option_ {
    text: String,
    korrekt: bool,
    karte: KarteId,
    /// Wie Djangos Vorlage: Ziffer und Buchstabe ("0A" …), verbesserungen.md Nr. 8.
    buchstabe: String,
}

#[derive(Template)]
#[template(path = "test_lernen_multiple_choice.html")]
struct McT {
    r: Rahmen,
    a: Abfragekarte,
    quelle_name: String,
    abbrechen_url: String,
    optionen: Vec<Option_>,
    prozent: i64,
    bprozent: i64,
}

#[derive(Template)]
#[template(path = "test_lernen_tippen.html")]
struct TippenT {
    r: Rahmen,
    a: Abfragekarte,
    quelle_name: String,
    bprozent: i64,
}

async fn test_lernen_modus<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = test_nummer(&anfrage);
    let modus = pfadteil(&anfrage, 4);
    let mut daten = Sitzungsdaten::von(&a);
    let mut sitzung = daten.lernsitzung();
    let (test, abfrage) =
        match oder_500!(
            z.anwendung
                .test_abfragen(konto(&a), id, &modus, &mut sitzung)
        ) {
            None => return seiten::nicht_gefunden(),
            Some(Testabfrage::UnbekannterModus) => {
                return seiten::umleitung(&format!("/tests/{id}/lernen/"));
            }
            Some(Testabfrage::NurKlassisch) => {
                return seiten::umleitung(&format!("/tests/{id}/lernen/klassisch/"));
            }
            Some(Testabfrage::Abfrage { test, abfrage }) => (test, abfrage),
        };
    daten.lernsitzung_setzen(&sitzung);
    if let Err(r) = daten.speichern(&z, &a).await {
        return r;
    }
    let abbrechen_url = format!("/tests/{id}/");
    let seite = Seite::neu(&z, &anfrage, &a, "");
    match abfrage {
        Abfrage::ZuWenigKarten | Abfrage::NurBeidseitig => {
            seite
                .zeigen(|r| {
                    FertigT {
                        r,
                        quelle_name: test.name,
                        abbrechen_url,
                        zuruecksetzen_url: String::new(),
                        modus: "",
                        fehler: Some("Mindestens 4 Karten für Multiple Choice benötigt."),
                    }
                    .render()
                })
                .await
        }
        Abfrage::Fertig => {
            let m = Lernmodus::aus_schluessel(&modus).map_or("", Lernmodus::schluessel);
            seite
                .zeigen(|r| {
                    FertigT {
                        r,
                        quelle_name: test.name,
                        abbrechen_url,
                        zuruecksetzen_url: format!("/tests/{id}/zuruecksetzen/"),
                        modus: m,
                        fehler: None,
                    }
                    .render()
                })
                .await
        }
        Abfrage::Karte(k) => {
            let k = *k;
            let prozent = k.fortschritt.prozent.clamp(0, 100);
            let bprozent = k.blockfortschritt.prozent.clamp(0, 100);
            match k.modus {
                Lernmodus::MultipleChoice => {
                    let optionen = k
                        .optionen
                        .iter()
                        .zip(["0A", "1B", "2C", "3D"])
                        .map(|(o, buchstabe)| Option_ {
                            text: o.text.clone(),
                            korrekt: o.korrekt,
                            karte: o.karte,
                            buchstabe: buchstabe.to_string(),
                        })
                        .collect();
                    seite
                        .zeigen(|r| {
                            McT {
                                r,
                                a: k,
                                quelle_name: test.name,
                                abbrechen_url,
                                optionen,
                                prozent,
                                bprozent,
                            }
                            .render()
                        })
                        .await
                }
                Lernmodus::Tippen => {
                    seite
                        .zeigen(|r| {
                            TippenT {
                                r,
                                a: k,
                                quelle_name: test.name,
                                bprozent,
                            }
                            .render()
                        })
                        .await
                }
                Lernmodus::Klassisch | Lernmodus::Rueckwaerts => {
                    let rueckwaerts = k.modus == Lernmodus::Rueckwaerts;
                    seite
                        .zeigen(|r| {
                            KarteT {
                                r,
                                a: k,
                                quelle_name: test.name,
                                abbrechen_url,
                                rueckwaerts,
                                prozent,
                                bprozent,
                            }
                            .render()
                        })
                        .await
                }
            }
        }
    }
}

async fn test_zuruecksetzen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    if anfrage.method() != Method::POST {
        return seiten::nur_post();
    }
    let id = test_nummer(&anfrage);
    if oder_500!(z.anwendung.test_zuruecksetzen(konto(&a), id)).is_none() {
        return seiten::nicht_gefunden();
    }
    seiten::umleitung(&format!("/tests/{id}/lernen/"))
}

// --- Fortschritt ---------------------------------------------------------------------------

#[derive(Template)]
#[template(path = "test_fortschritt.html")]
struct FortschrittT {
    r: Rahmen,
    id: TestId,
    name: String,
    k: Kennzahlen,
    zuletzt: Option<String>,
    problemkarten: Vec<Problemkarte>,
}

async fn test_fortschritt<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(angemeldet(&anfrage));
    let id = test_nummer(&anfrage);
    let Some((test, au)) = oder_500!(z.anwendung.testfortschritt(konto(&a), id)) else {
        return seiten::nicht_gefunden();
    };
    let t = FortschrittT {
        r: Rahmen::leer(),
        id,
        name: test.name,
        k: Kennzahlen::aus_auswertung(&au),
        zuletzt: au
            .zuletzt_gelernt
            .map(|t| format::tag_monat(z.anwendung.lokaler_tag(t))),
        problemkarten: au.problemkarten,
    };
    Seite::neu(&z, &anfrage, &a, "")
        .zeigen(|r| FortschrittT { r, ..t }.render())
        .await
}
