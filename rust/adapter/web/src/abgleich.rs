//! Die Schnittstelle der eigenen PWA (Welle 4, KK-35): `api/karte/<id>/antwort/` (Antwort online),
//! `api/sync/pull/` (Abzug für die Offline-Nutzung) und `api/sync/push/` (Offline-Antwort
//! nachreichen). Antworten sind JSON wie Djangos `JsonResponse`; Anonyme gehen wie bei jeder Seite
//! auf die Anmeldung (302), CSRF prüft die Schicht davor.

use axum::body::Bytes;
use axum::extract::{Request, State};
use axum::http::{Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use chrono::NaiveDate;
use karteikarten_domain::anwendung::abgleich::{Offlineabzug, bloecke_aus_parameter};
use karteikarten_domain::id::{KarteId, LernblockId};
use karteikarten_domain::leitner::Kartenstand;
use karteikarten_domain::ports::{Bestaende, Umwelt};
use serde_json::Value;

use crate::anmelden::voller_pfad;
use crate::{Angemeldet, Felder, Zustand, seiten};

/// Ein JSON-Text; die Schlüssel bleiben in der Reihenfolge der Django-Fassung.
struct Json(String);

fn text(t: &str) -> Json {
    Json(serde_json::to_string(t).unwrap_or_else(|_| "\"\"".into()))
}

fn zahl(n: i64) -> Json {
    Json(n.to_string())
}

fn wahr(b: bool) -> Json {
    Json(if b { "true" } else { "false" }.into())
}

fn tag(d: NaiveDate) -> Json {
    text(&d.format("%Y-%m-%d").to_string())
}

/// Ein gespeichertes `JSONField`, wie es ist; ungültiger Text (gibt es wegen `JSON_VALID` nicht)
/// wird `null`.
fn gespeichert(roh: &str) -> Json {
    match serde_json::from_str::<Value>(roh) {
        Ok(_) => Json(roh.to_string()),
        Err(_) => Json("null".into()),
    }
}

fn objekt(paare: Vec<(&str, Json)>) -> Json {
    let innen: Vec<String> = paare
        .into_iter()
        .map(|(k, v)| format!("{}: {}", text(k).0, v.0))
        .collect();
    Json(format!("{{{}}}", innen.join(", ")))
}

fn liste(teile: impl IntoIterator<Item = Json>) -> Json {
    let innen: Vec<String> = teile.into_iter().map(|j| j.0).collect();
    Json(format!("[{}]", innen.join(", ")))
}

fn antwort(status: StatusCode, j: Json) -> Response {
    (status, [(header::CONTENT_TYPE, "application/json")], j.0).into_response()
}

fn fehler_json(status: StatusCode, meldung: &str) -> Response {
    antwort(status, objekt(vec![("error", text(meldung))]))
}

fn angemeldet(anfrage: &Request) -> Result<Angemeldet, Response> {
    anfrage
        .extensions()
        .get::<Angemeldet>()
        .cloned()
        .ok_or_else(|| seiten::zur_anmeldung(&voller_pfad(anfrage)))
}

/// `@login_required` und `@require_POST` in Djangos Reihenfolge.
fn angemeldet_post(anfrage: &Request) -> Result<Angemeldet, Response> {
    let a = angemeldet(anfrage)?;
    if anfrage.method() != Method::POST {
        return Err(seiten::nur_post());
    }
    Ok(a)
}

/// Die Nummer aus dem Pfad (`<int:pk>`); die Schicht `aufloesen` hat Ziffern schon geprüft.
fn nummer_im_pfad(anfrage: &Request, vor: &str) -> Option<i64> {
    anfrage
        .uri()
        .path()
        .strip_prefix(vor)?
        .split('/')
        .next()?
        .parse()
        .ok()
}

/// Der letzte Wert eines Formularfelds (`QueryDict.get`), `None`, wenn es fehlt.
fn feld<'a>(felder: &'a Felder, name: &str) -> Option<&'a str> {
    felder
        .0
        .iter()
        .rev()
        .find(|(k, _)| k == name)
        .map(|(_, w)| w.as_str())
}

fn stand_json(s: &Kartenstand) -> (Json, Json) {
    (zahl(i64::from(s.stufe.get())), tag(s.naechste_wiederholung))
}

/// `POST api/karte/<id>/antwort/` (`karte_antwort`): `richtig` gilt nur als genau `true`, der
/// Modus wird ungeprüft gespeichert.
pub async fn karte_antwort<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = match angemeldet_post(&anfrage) {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Some(karte) = nummer_im_pfad(&anfrage, "/api/karte/") else {
        return seiten::nicht_gefunden();
    };
    let felder = anfrage
        .extensions()
        .get::<Felder>()
        .cloned()
        .unwrap_or_default();
    let richtig = feld(&felder, "richtig") == Some("true");
    let modus = feld(&felder, "modus").unwrap_or("klassisch");
    match z
        .anwendung
        .antwort_verbuchen(
            a.konto.benutzer.id,
            KarteId::from_trusted(karte),
            richtig,
            modus,
        )
        .await
    {
        Ok(Some(stand)) => {
            let (fach, faellig) = stand_json(&stand);
            antwort(
                StatusCode::OK,
                objekt(vec![
                    ("success", wahr(true)),
                    ("neues_fach", fach),
                    ("naechste_wiederholung", faellig),
                ]),
            )
        }
        Ok(None) => seiten::nicht_gefunden(),
        Err(e) => seiten::fehler_500(&e),
    }
}

fn abzug_json(abzug: &Offlineabzug) -> Json {
    let bloecke = abzug.bloecke.iter().map(|b| {
        objekt(vec![
            ("id", zahl(b.id.get())),
            ("name", text(&b.name)),
            ("beschreibung", text(&b.beschreibung)),
            ("thema", text(&b.thema)),
            ("bidirektional", wahr(b.bidirektional)),
        ])
    });
    let karten = abzug.karten.iter().map(|k| {
        objekt(vec![
            ("id", zahl(k.id.get())),
            ("lernblock_id", zahl(k.lernblock.get())),
            ("begriff", text(&k.begriff)),
            ("definition", text(&k.definition)),
            ("beispiele", text(&k.beispiele)),
            ("beispiel_json", gespeichert(&k.beispiel_json)),
            ("zusatz_label", text(&k.zusatz_label)),
            ("zusatz_wert", text(&k.zusatz_wert)),
            ("zusatz_json", gespeichert(&k.zusatz_json)),
            ("tags", gespeichert(&k.tags)),
            ("seite", text(&k.seite)),
        ])
    });
    let staende = abzug.staende.iter().map(|s| {
        let (fach, faellig) = stand_json(s);
        objekt(vec![
            ("karte_id", zahl(s.karte.get())),
            ("fach", fach),
            ("naechste_wiederholung", faellig),
        ])
    });
    objekt(vec![
        ("lernbloecke", liste(bloecke)),
        ("karten", liste(karten)),
        ("status", liste(staende)),
        ("timestamp", tag(abzug.heute)),
    ])
}

/// Der Wert des Parameters `bloecke` (der letzte, wie `QueryDict.get`), sonst leer.
fn parameter_bloecke(anfrage: &Request) -> Vec<LernblockId> {
    let roh = anfrage.uri().query().unwrap_or("");
    let wert = crate::schutz::urlencoded(roh.as_bytes())
        .into_iter()
        .rev()
        .find(|(k, _)| k == "bloecke")
        .map(|(_, w)| w)
        .unwrap_or_default();
    bloecke_aus_parameter(&wert)
}

/// `api/sync/pull/` (`sync_pull`, jede Methode): Blöcke, Karten und eigener Lernstand.
pub async fn sync_pull<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = match angemeldet(&anfrage) {
        Ok(a) => a,
        Err(r) => return r,
    };
    let genannt = parameter_bloecke(&anfrage);
    match z
        .anwendung
        .offline_abzug(a.konto.benutzer.id, &genannt)
        .await
    {
        Ok(abzug) => antwort(StatusCode::OK, abzug_json(&abzug)),
        Err(e) => seiten::fehler_500(&e),
    }
}

/// Wie Pythons Wahrheitswert eines JSON-Werts (`if richtig:`).
fn wahrheit(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Die Kartennummer wie `Karteikarte.objects.get(pk=karte_id)`: fehlt sie oder ist sie `null`,
/// gibt es keine Karte (404); Zahlen und Text gehen durch Pythons `int()`; was `int()` ablehnt,
/// ist 400.
enum Kartennummer {
    Keine,
    Nummer(i64),
    Ungueltig,
}

fn kartennummer(v: Option<&Value>) -> Kartennummer {
    match v {
        None | Some(Value::Null) => Kartennummer::Keine,
        Some(Value::Bool(b)) => Kartennummer::Nummer(i64::from(*b)),
        Some(Value::Number(n)) => match n.as_i64() {
            Some(i) => Kartennummer::Nummer(i),
            // `int(2.7)` schneidet ab; außerhalb von i64 gibt es die Karte nicht.
            None => n
                .as_f64()
                .map(f64::trunc)
                .filter(|f| f.abs() < 9.0e18)
                .map_or(Kartennummer::Keine, |f| Kartennummer::Nummer(f as i64)),
        },
        Some(Value::String(s)) => python_int(s).map_or(Kartennummer::Ungueltig, |n| {
            n.map_or(Kartennummer::Keine, Kartennummer::Nummer)
        }),
        Some(_) => Kartennummer::Ungueltig,
    }
}

/// Pythons `int(text)`: Leerraum am Rand, ein Vorzeichen, Ziffern mit einzelnen `_` dazwischen.
/// `Err` heißt „kein int“ (400), `Ok(None)` eine Zahl außerhalb von i64 (keine Karte).
fn python_int(s: &str) -> Result<Option<i64>, ()> {
    let t = s.trim();
    let (minus, ziffern) = match (t.strip_prefix('-'), t.strip_prefix('+')) {
        (Some(rest), _) => (true, rest),
        (None, Some(rest)) => (false, rest),
        (None, None) => (false, t),
    };
    let gueltig = !ziffern.is_empty()
        && !ziffern.starts_with('_')
        && !ziffern.ends_with('_')
        && !ziffern.contains("__")
        && ziffern.chars().all(|z| z.is_ascii_digit() || z == '_');
    if !gueltig {
        return Err(());
    }
    let rein: String = ziffern.chars().filter(|z| *z != '_').collect();
    let mit_vorzeichen = if minus { format!("-{rein}") } else { rein };
    Ok(mit_vorzeichen.parse::<i64>().ok())
}

/// Der Modus wie `data.get("modus", "klassisch")`: Text bleibt, `null` und Fehlen sind
/// „klassisch“, andere Werte gehen als Text ein (Django: `str(wert)`; Abweichung in
/// `widersprueche.md`).
fn modus_aus(v: Option<&Value>) -> String {
    match v {
        None | Some(Value::Null) => "klassisch".into(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(true)) => "True".into(),
        Some(Value::Bool(false)) => "False".into(),
        Some(anders) => anders.to_string(),
    }
}

/// `POST api/sync/push/` (`sync_push`): eine Offline-Antwort `{"type": "antwort", ...}`.
pub async fn sync_push<B: Bestaende, U: Umwelt>(
    State(z): State<Zustand<B, U>>,
    anfrage: Request,
) -> Response {
    let a = match angemeldet_post(&anfrage) {
        Ok(a) => a,
        Err(r) => return r,
    };
    let Ok(roh): Result<Bytes, _> =
        axum::body::to_bytes(anfrage.into_body(), 32 * 1024 * 1024).await
    else {
        return fehler_json(StatusCode::BAD_REQUEST, "Invalid JSON");
    };
    let Ok(Value::Object(daten)) = serde_json::from_slice::<Value>(&roh) else {
        return fehler_json(StatusCode::BAD_REQUEST, "Invalid JSON");
    };
    if daten.get("type").and_then(Value::as_str) != Some("antwort") {
        return fehler_json(StatusCode::BAD_REQUEST, "Unknown action type");
    }
    let roh_nummer = daten.get("karte_id");
    let karte = match kartennummer(roh_nummer) {
        Kartennummer::Nummer(n) if n > 0 => KarteId::from_trusted(n),
        Kartennummer::Nummer(_) | Kartennummer::Keine => {
            return fehler_json(StatusCode::NOT_FOUND, "Karte not found");
        }
        Kartennummer::Ungueltig => {
            return fehler_json(StatusCode::BAD_REQUEST, "Invalid karte_id");
        }
    };
    let richtig = daten.get("richtig").is_some_and(wahrheit);
    let modus = modus_aus(daten.get("modus"));
    match z
        .anwendung
        .antwort_verbuchen(a.konto.benutzer.id, karte, richtig, &modus)
        .await
    {
        Ok(Some(stand)) => {
            let (fach, faellig) = stand_json(&stand);
            antwort(
                StatusCode::OK,
                objekt(vec![
                    ("success", wahr(true)),
                    (
                        "karte_id",
                        Json(roh_nummer.map_or_else(|| "null".into(), Value::to_string)),
                    ),
                    (
                        "neuer_status",
                        objekt(vec![("fach", fach), ("naechste_wiederholung", faellig)]),
                    ),
                ]),
            )
        }
        Ok(None) => fehler_json(StatusCode::NOT_FOUND, "Karte not found"),
        Err(e) => seiten::fehler_500(&e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nummer(v: Value) -> Option<Option<i64>> {
        match kartennummer(Some(&v)) {
            Kartennummer::Keine => Some(None),
            Kartennummer::Nummer(n) => Some(Some(n)),
            Kartennummer::Ungueltig => None,
        }
    }

    #[test]
    fn kartennummer_wie_python_int() {
        assert_eq!(nummer(serde_json::json!(7)), Some(Some(7)));
        assert_eq!(nummer(serde_json::json!("7")), Some(Some(7)));
        assert_eq!(nummer(serde_json::json!(" +1_2 ")), Some(Some(12)));
        assert_eq!(nummer(serde_json::json!(2.7)), Some(Some(2)));
        assert_eq!(nummer(serde_json::json!(true)), Some(Some(1)));
        assert_eq!(nummer(serde_json::json!(null)), Some(None));
        assert_eq!(
            nummer(serde_json::json!("99999999999999999999")),
            Some(None)
        );
        assert_eq!(nummer(serde_json::json!("abc")), None);
        assert_eq!(nummer(serde_json::json!("1.5")), None);
        assert_eq!(nummer(serde_json::json!("1__2")), None);
        assert_eq!(nummer(serde_json::json!("")), None);
        assert_eq!(nummer(serde_json::json!([1])), None);
        assert!(matches!(kartennummer(None), Kartennummer::Keine));
    }

    #[test]
    fn wahrheit_wie_python() {
        assert!(!wahrheit(&serde_json::json!(0)));
        assert!(!wahrheit(&serde_json::json!("")));
        assert!(!wahrheit(&serde_json::json!(null)));
        assert!(wahrheit(&serde_json::json!("false")));
        assert!(wahrheit(&serde_json::json!(1)));
        assert!(wahrheit(&serde_json::json!(true)));
    }

    #[test]
    fn json_in_django_reihenfolge() {
        let j = objekt(vec![("b", zahl(1)), ("a", text("ä\"x"))]);
        assert_eq!(j.0, r#"{"b": 1, "a": "ä\"x"}"#);
        assert_eq!(gespeichert("{\"fr\": \"x\"}").0, "{\"fr\": \"x\"}");
        assert_eq!(gespeichert("kaputt").0, "null");
    }
}
