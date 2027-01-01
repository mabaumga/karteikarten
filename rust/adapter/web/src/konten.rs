//! Paket 5e der Welle 5 (KK-36): Benutzerverwaltung und Sicherung. Verhalten wie
//! `benutzer_liste`, `benutzer_erstellen`, `benutzer_bearbeiten`, `benutzer_loeschen`,
//! `backup_liste`, `backup_erstellen` und `backup_download` in `views.py`; alles nur für
//! Mitarbeiter. Die Sicherung schreibt JSON-Dateien in das Verzeichnis `KK_SICHERUNG`
//! (`Einstellungen::sicherung`), das Dateiformat steht in [`sicherung`].

mod sicherung;

use std::path::Path;

use askama::Template;
use axum::extract::{Request, State};
use axum::http::{HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use chassis_zugang::kennwort;
use karteikarten_domain::anwendung::kontenpflege::{
    Buchzeile, Kontoformular, Loeschung, NAME_VERGEBEN, SELBST_LOESCHEN,
};
use karteikarten_domain::id::BenutzerId;
use karteikarten_domain::ports::{Bestaende, Konto, Kontoanlage, Umwelt};
use karteikarten_domain::statistik::quote;

use crate::rahmen::{Rahmen, Seite, Sitzungsdaten, felder, mitarbeiter, pfadnummer, umleiten};
use crate::schutz::salz;
use crate::{Felder, Routen, Zustand, seiten};

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    vec![
        ("/admin-benutzer/", any(benutzer_liste::<B, U>)),
        ("/admin-benutzer/neu/", any(benutzer_erstellen::<B, U>)),
        (
            "/admin-benutzer/{konto}/bearbeiten/",
            any(benutzer_bearbeiten::<B, U>),
        ),
        (
            "/admin-benutzer/{konto}/loeschen/",
            any(benutzer_loeschen::<B, U>),
        ),
        ("/admin-backup/", any(backup_liste::<B, U>)),
        ("/admin-backup/erstellen/", any(backup_erstellen::<B, U>)),
        (
            "/admin-backup/download/{datei}/",
            any(backup_download::<B, U>),
        ),
    ]
}

fn ist_post(anfrage: &Request) -> bool {
    anfrage.method() == Method::POST
}

// --- Benutzer: Liste -----------------------------------------------------------------------

struct Zeile {
    konto: Konto,
    eigenes: bool,
}

#[derive(Template)]
#[template(path = "benutzer_liste.html")]
struct ListeT {
    r: Rahmen,
    zeilen: Vec<Zeile>,
}

async fn benutzer_liste<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let konten = oder_500!(z.anwendung.konten());
    let zeilen = konten
        .into_iter()
        .map(|konto| Zeile {
            eigenes: konto.benutzer.id == a.konto.benutzer.id,
            konto,
        })
        .collect();
    Seite::neu(&z, &anfrage, &a, "")
        .mit_meldungen()
        .zeigen(|r| ListeT { r, zeilen }.render())
        .await
}

// --- Benutzer: Formular --------------------------------------------------------------------

struct Statistik {
    streak: i64,
    gelernt: i64,
    quote: i64,
}

#[derive(Template)]
#[template(path = "benutzer_form.html")]
struct FormT {
    r: Rahmen,
    aktion: &'static str,
    bearbeiten: bool,
    fehler: Vec<String>,
    benutzername: String,
    email: String,
    vorname: String,
    nachname: String,
    mitarbeiter: bool,
    aktiv: bool,
    statistik: Option<Statistik>,
}

fn formular(f: &Felder) -> Kontoformular {
    Kontoformular {
        benutzername: f.wert("username").to_string(),
        vorname: f.wert("first_name").to_string(),
        nachname: f.wert("last_name").to_string(),
        email: f.wert("email").to_string(),
        kennwort: if f.hat("password") {
            f.wert("password").to_string()
        } else {
            f.wert("reset_password").to_string()
        },
        mitarbeiter: f.wert("is_staff") == "on",
        aktiv: f.wert("is_active") == "on",
    }
}

/// Hasht ein Kennwort (Runden aus den Einstellungen, Salz aus dem Zufall des Systems).
fn hashen<B, U>(z: &Zustand<B, U>, klar: &str) -> Result<String, Response> {
    let Some(s) = salz() else {
        return Err(seiten::fehler_500(&karteikarten_domain::ports::Fehler(
            "kein Zufall".into(),
        )));
    };
    Ok(kennwort::hashen(klar, &s, z.einstellungen.kennwort_runden))
}

async fn benutzer_erstellen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let f = felder(&anfrage);
    let mut fehler: Vec<String> = Vec::new();
    if ist_post(&anfrage) {
        let eingabe = formular(&f);
        fehler = oder_500!(z.anwendung.konto_anlegen_pruefen(&eingabe))
            .into_iter()
            .map(str::to_string)
            .collect();
        if fehler.is_empty() {
            let hash = oder_antwort!(hashen(&z, eingabe.kennwort.trim()));
            match oder_500!(z.anwendung.konto_anlegen(&eingabe, hash)) {
                Kontoanlage::Angelegt(_) => {
                    let mut daten = Sitzungsdaten::von(&a);
                    daten.melden(
                        "success",
                        format!(
                            "Benutzer \"{}\" wurde erstellt.",
                            eingabe.benutzername.trim()
                        ),
                    );
                    return umleiten(&z, &a, &mut daten, "/admin-benutzer/").await;
                }
                Kontoanlage::NameVergeben => fehler.push(NAME_VERGEBEN.to_string()),
            }
        }
    }
    // Wie die Django-Vorlage: die Eingabe roh zurück, das Häkchen „Administrator“ nicht.
    let t = FormT {
        r: Rahmen::leer(),
        aktion: "erstellen",
        bearbeiten: false,
        fehler,
        benutzername: f.wert("username").to_string(),
        email: f.wert("email").to_string(),
        vorname: f.wert("first_name").to_string(),
        nachname: f.wert("last_name").to_string(),
        mitarbeiter: false,
        aktiv: false,
        statistik: None,
    };
    Seite::neu(&z, &anfrage, &a, "")
        .zeigen(|r| FormT { r, ..t }.render())
        .await
}

async fn benutzer_bearbeiten<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let id = BenutzerId::from_trusted(pfadnummer(&anfrage, 2));
    let Some(konto) = oder_500!(z.anwendung.konto_mit_statistik(id)) else {
        return seiten::nicht_gefunden();
    };
    let mut fehler: Vec<String> = Vec::new();
    // Die Werte der Seite: bei einem Fehler die geänderten (Django ändert das Objekt vor der
    // Prüfung), sonst die gespeicherten.
    let mut werte = (
        konto.email.clone(),
        konto.benutzer.vorname.clone(),
        konto.benutzer.nachname.clone(),
        konto.benutzer.ist_mitarbeiter,
        konto.aktiv,
    );
    if ist_post(&anfrage) {
        let eingabe = formular(&felder(&anfrage));
        werte = (
            eingabe.email.trim().to_string(),
            eingabe.vorname.trim().to_string(),
            eingabe.nachname.trim().to_string(),
            eingabe.mitarbeiter,
            eingabe.aktiv,
        );
        fehler = z
            .anwendung
            .konto_aendern_pruefen(&eingabe)
            .into_iter()
            .map(str::to_string)
            .collect();
        if fehler.is_empty() {
            let neu = eingabe.kennwort.trim();
            let hash = if neu.is_empty() {
                None
            } else {
                Some(oder_antwort!(hashen(&z, neu)))
            };
            if !oder_500!(z.anwendung.konto_aendern(id, &eingabe, hash)) {
                return seiten::nicht_gefunden();
            }
            let mut daten = Sitzungsdaten::von(&a);
            daten.melden(
                "success",
                format!(
                    "Benutzer \"{}\" wurde aktualisiert.",
                    konto.benutzer.benutzername
                ),
            );
            return umleiten(&z, &a, &mut daten, "/admin-benutzer/").await;
        }
    }
    let gelernt = konto.gesamt_gelernt;
    let t = FormT {
        r: Rahmen::leer(),
        aktion: "bearbeiten",
        bearbeiten: true,
        fehler,
        benutzername: konto.benutzer.benutzername.clone(),
        email: werte.0,
        vorname: werte.1,
        nachname: werte.2,
        mitarbeiter: werte.3,
        aktiv: werte.4,
        statistik: Some(Statistik {
            streak: konto.streak,
            gelernt,
            quote: quote(
                usize::try_from(konto.gesamt_richtig).unwrap_or(0),
                usize::try_from(gelernt).unwrap_or(0),
            ),
        }),
    };
    Seite::neu(&z, &anfrage, &a, "")
        .zeigen(|r| FormT { r, ..t }.render())
        .await
}

async fn benutzer_loeschen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    if !ist_post(&anfrage) {
        return seiten::nur_post();
    }
    let id = BenutzerId::from_trusted(pfadnummer(&anfrage, 2));
    let Some(ergebnis) = oder_500!(z.anwendung.konto_loeschen(a.konto.benutzer.id, id)) else {
        return seiten::nicht_gefunden();
    };
    let mut daten = Sitzungsdaten::von(&a);
    match ergebnis {
        Loeschung::Selbst => daten.melden("error", SELBST_LOESCHEN),
        Loeschung::Geloescht(name) => {
            daten.melden("success", format!("Benutzer \"{name}\" wurde geloescht."));
        }
    }
    umleiten(&z, &a, &mut daten, "/admin-benutzer/").await
}

// --- Sicherung -----------------------------------------------------------------------------

struct Sicherungsdatei {
    name: String,
    /// Der Name als Pfadstück der Download-Adresse.
    adresse: String,
    groesse: String,
    erstellt: String,
}

#[derive(Template)]
#[template(path = "backup_liste.html")]
struct SicherungT {
    r: Rahmen,
    gesamt_karten: usize,
    buecher: Vec<Buchzeile>,
    sicherungen: Vec<Sicherungsdatei>,
}

/// Djangos `filesizeformat` auf Deutsch: „1 Byte“, „12 Bytes“, „1,5 KB“ (mit festem Leerzeichen).
fn dateigroesse(bytes: u64) -> String {
    const NBSP: char = '\u{a0}';
    if bytes == 1 {
        return format!("1{NBSP}Byte");
    }
    if bytes < 1024 {
        return format!("{bytes}{NBSP}Bytes");
    }
    let einheiten = ["KB", "MB", "GB", "TB", "PB"];
    let mut wert = bytes as f64 / 1024.0;
    let mut i = 0;
    while wert >= 1024.0 && i + 1 < einheiten.len() {
        wert /= 1024.0;
        i += 1;
    }
    format!("{:.1}{NBSP}{}", wert, einheiten[i]).replace('.', ",")
}

/// Prozentkodierung eines Pfadstücks (Pythons `quote`).
fn pfadstueck(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// Das Pfadstück zurück in Text (nur gültiges UTF-8, sonst `None`).
fn pfadstueck_lesen(roh: &str) -> Option<String> {
    let b = roh.as_bytes();
    let mut aus = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' {
            let hex = roh.get(i + 1..i + 3)?;
            aus.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            aus.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(aus).ok()
}

/// Die `*.json`-Dateien des Verzeichnisses, neueste zuerst (`list_backups`). Ein fehlendes
/// Verzeichnis ist leer.
fn sicherungen_lesen(ordner: &Path) -> Vec<(String, u64, chrono::NaiveDateTime)> {
    let Ok(eintraege) = std::fs::read_dir(ordner) else {
        return Vec::new();
    };
    let mut liste: Vec<_> = eintraege
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            if !name.ends_with(".json") {
                return None;
            }
            let meta = e.metadata().ok()?;
            if !meta.is_file() {
                return None;
            }
            let geaendert = chrono::DateTime::<chrono::Utc>::from(meta.modified().ok()?);
            Some((name, meta.len(), geaendert.naive_utc()))
        })
        .collect();
    liste.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    liste
}

async fn backup_liste<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let (buecher, gesamt_karten) = oder_500!(z.anwendung.sicherung_uebersicht());
    let sicherungen = sicherungen_lesen(&z.einstellungen.sicherung)
        .into_iter()
        .map(|(name, groesse, geaendert)| Sicherungsdatei {
            adresse: pfadstueck(&name),
            groesse: dateigroesse(groesse),
            erstellt: z
                .anwendung
                .lokale_zeit(geaendert)
                .format("%d.%m.%Y %H:%M")
                .to_string(),
            name,
        })
        .collect();
    Seite::neu(&z, &anfrage, &a, "")
        .mit_meldungen()
        .zeigen(|r| {
            SicherungT {
                r,
                gesamt_karten,
                buecher,
                sicherungen,
            }
            .render()
        })
        .await
}

async fn backup_erstellen<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    if !ist_post(&anfrage) {
        return seiten::nur_post();
    }
    let f = felder(&anfrage);
    let jetzt = z.anwendung.lokale_zeit(z.anwendung.jetzt());
    let zeitstempel = jetzt.format("%Y%m%d_%H%M%S").to_string();
    let export_datum = jetzt.format("%Y-%m-%dT%H:%M:%S%.6f").to_string();
    let export_datum = export_datum.trim_end_matches(".000000").to_string();
    let buecher = oder_500!(z.anwendung.sicherungsinhalt());
    let ordner = &z.einstellungen.sicherung;
    if let Err(e) = std::fs::create_dir_all(ordner) {
        return seiten::fehler_500(&karteikarten_domain::ports::Fehler(format!(
            "Sicherungsordner: {e}"
        )));
    }
    let mut daten = Sitzungsdaten::von(&a);
    if f.wert("modus") == "single" {
        let name = format!("{}.json", z.anwendung.dateiname_komplett(&zeitstempel));
        let alle: Vec<_> = buecher
            .iter()
            .map(|b| sicherung::buch(b, &export_datum))
            .collect();
        if let Err(e) = std::fs::write(
            ordner.join(&name),
            sicherung::text(&serde_json::Value::Array(alle)),
        ) {
            return seiten::fehler_500(&karteikarten_domain::ports::Fehler(format!(
                "Sicherung schreiben: {e}"
            )));
        }
        daten.melden("success", format!("Backup erstellt: {name}"));
    } else {
        // Wie Django: eine Datei, die sich nicht schreiben lässt, wird übersprungen.
        let geschrieben = buecher
            .iter()
            .filter(|b| {
                let name = format!("{}.json", z.anwendung.dateiname_buch(b, &zeitstempel));
                std::fs::write(
                    ordner.join(name),
                    sicherung::text(&sicherung::buch(b, &export_datum)),
                )
                .is_ok()
            })
            .count();
        daten.melden("success", format!("{geschrieben} Backup-Dateien erstellt."));
    }
    umleiten(&z, &a, &mut daten, "/admin-backup/").await
}

/// Der Kopf `Content-Disposition` für einen Download (Djangos `FileResponse`).
fn anhang(name: &str) -> String {
    if name.is_ascii() && !name.contains(['"', '\\', '\r', '\n']) {
        format!("attachment; filename=\"{name}\"")
    } else {
        format!("attachment; filename*=utf-8''{}", pfadstueck(name))
    }
}

async fn backup_download<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = oder_antwort!(mitarbeiter(&anfrage));
    let roh = anfrage.uri().path().split('/').nth(3).unwrap_or_default();
    let Some(name) = pfadstueck_lesen(roh) else {
        return seiten::nicht_gefunden();
    };
    // Django löst `<str:filename>` erst nach dem Dekodieren auf: ein Schrägstrich passt nicht.
    if name.contains('/') {
        return seiten::nicht_gefunden();
    }
    // Nur Namen aus dem Verzeichnis selbst: gesucht wird in der Liste, nie über einen Pfad.
    let gefunden = sicherungen_lesen(&z.einstellungen.sicherung)
        .into_iter()
        .any(|(n, ..)| n == name);
    let inhalt = if gefunden {
        std::fs::read(z.einstellungen.sicherung.join(&name)).ok()
    } else {
        None
    };
    let Some(inhalt) = inhalt else {
        let mut daten = Sitzungsdaten::von(&a);
        daten.melden("error", "Backup-Datei nicht gefunden.");
        return umleiten(&z, &a, &mut daten, "/admin-backup/").await;
    };
    let mut antwort = (StatusCode::OK, inhalt).into_response();
    antwort.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    if let Ok(w) = HeaderValue::from_str(&anhang(&name)) {
        antwort.headers_mut().insert(header::CONTENT_DISPOSITION, w);
    }
    antwort
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groesse_wie_django_de() {
        assert_eq!(dateigroesse(0), "0\u{a0}Bytes");
        assert_eq!(dateigroesse(1), "1\u{a0}Byte");
        assert_eq!(dateigroesse(1536), "1,5\u{a0}KB");
        assert_eq!(dateigroesse(5 * 1024 * 1024), "5,0\u{a0}MB");
    }

    #[test]
    fn pfadstueck_hin_und_zurueck() {
        assert_eq!(pfadstueck("Größe 1.json"), "Gr%C3%B6%C3%9Fe%201.json");
        assert_eq!(
            pfadstueck_lesen("Gr%C3%B6%C3%9Fe%201.json").as_deref(),
            Some("Größe 1.json")
        );
        assert_eq!(pfadstueck_lesen("%2E%2E%2Fx").as_deref(), Some("../x"));
        assert!(pfadstueck_lesen("%zz").is_none());
    }

    #[test]
    fn anhang_kopf() {
        assert_eq!(anhang("a.json"), "attachment; filename=\"a.json\"");
        assert!(anhang("ä.json").starts_with("attachment; filename*=utf-8''"));
    }
}
