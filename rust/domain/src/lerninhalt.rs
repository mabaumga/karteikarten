//! Die Datei des JSON-Uploads (KK-18): Lerninhalte eines Buchs nach dem Schema
//! `docs/input/json/schema/lerninhalt_schema.json`, wie der `JSONImporter` der Django-Fassung sie
//! liest. Die Rust-Fassung nimmt sie per Upload an, nicht aus einem Import-Ordner.
//!
//! [`lesen`] prüft die Datei **streng**: zuerst die Pflichtfelder in Djangos Reihenfolge und mit
//! Djangos Meldungen (`validate_json`), dazu Typen, Längen der Spalten und doppelte Namen, die
//! Django ungeprüft übernimmt oder mit einem Fehler 500 quittiert (`rust/docs/widersprueche.md`).
//! Eine Meldung nennt nur die Stelle (Unit, Block, Karte, Feld), nie den Inhalt der Datei.
//!
//! Die JSON-Felder der Karten (`beispiel_json`, `zusatz_json`, `tags`) behalten die Reihenfolge
//! der Schlüssel: Django nimmt das erste Zusatzfeld als `zusatz_label`. Geschrieben werden sie wie
//! Djangos `JSONField` (`json.dumps` mit `ensure_ascii`), siehe [`Json::als_text`].

use std::fmt;

use serde::de::{self, Deserialize, Deserializer, MapAccess, SeqAccess, Visitor};

/// Größte Datei, die der Upload annimmt (die größte Datei der Beispiele hat 4 KB, ein Buch mit
/// 2.000 Karten etwa 400 KB).
pub const GROESSTE_DATEI: usize = 2 * 1024 * 1024;

/// Ein JSON-Wert, Objekte mit der Reihenfolge der Schlüssel (wie ein Python-`dict`). Zahlen bleiben
/// als Text, so wie Python sie ausgibt (`str(5)`, `str(1.5)`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Json {
    Null,
    Wahrheit(bool),
    Zahl(String),
    Text(String),
    Liste(Vec<Json>),
    Objekt(Vec<(String, Json)>),
}

impl Json {
    /// Ein leeres Objekt (`default=dict`).
    pub fn objekt() -> Self {
        Json::Objekt(Vec::new())
    }

    /// Eine leere Liste (`default=list`).
    pub fn liste() -> Self {
        Json::Liste(Vec::new())
    }

    /// Liest einen gespeicherten JSON-Text; kaputter Text bleibt als Text erhalten (zählt damit beim
    /// Vergleich als anders).
    pub fn aus_text(text: &str) -> Self {
        serde_json::from_str(text).unwrap_or_else(|_| Json::Text(text.to_string()))
    }

    /// Pythons Wahrheitswert: `null`, `false`, 0, leerer Text, leere Liste und leeres Objekt sind
    /// falsch.
    pub fn wahr(&self) -> bool {
        match self {
            Json::Null => false,
            Json::Wahrheit(b) => *b,
            Json::Zahl(z) => z.parse::<f64>().is_ok_and(|f| f != 0.0),
            Json::Text(t) => !t.is_empty(),
            Json::Liste(l) => !l.is_empty(),
            Json::Objekt(o) => !o.is_empty(),
        }
    }

    /// Der Text, den Djangos `JSONField` speichert: `json.dumps(wert)` mit Pythons Vorgaben
    /// (`", "` und `": "` als Trenner, Nicht-ASCII als `\uXXXX`).
    pub fn als_text(&self) -> String {
        let mut aus = String::new();
        self.schreiben(&mut aus);
        aus
    }

    fn schreiben(&self, aus: &mut String) {
        match self {
            Json::Null => aus.push_str("null"),
            Json::Wahrheit(true) => aus.push_str("true"),
            Json::Wahrheit(false) => aus.push_str("false"),
            Json::Zahl(z) => aus.push_str(z),
            Json::Text(t) => text_schreiben(t, aus),
            Json::Liste(l) => {
                aus.push('[');
                for (i, w) in l.iter().enumerate() {
                    if i > 0 {
                        aus.push_str(", ");
                    }
                    w.schreiben(aus);
                }
                aus.push(']');
            }
            Json::Objekt(o) => {
                aus.push('{');
                for (i, (k, w)) in o.iter().enumerate() {
                    if i > 0 {
                        aus.push_str(", ");
                    }
                    text_schreiben(k, aus);
                    aus.push_str(": ");
                    w.schreiben(aus);
                }
                aus.push('}');
            }
        }
    }

    /// Pythons `str()` eines Werts, soweit [`lesen`] ihn zulässt (Text oder Zahl).
    fn python_str(&self) -> String {
        match self {
            Json::Text(t) | Json::Zahl(t) => t.clone(),
            andere => andere.als_text(),
        }
    }
}

/// Ein Text wie `json.dumps` mit `ensure_ascii=True`.
fn text_schreiben(t: &str, aus: &mut String) {
    aus.push('"');
    for c in t.chars() {
        match c {
            '"' => aus.push_str("\\\""),
            '\\' => aus.push_str("\\\\"),
            '\n' => aus.push_str("\\n"),
            '\r' => aus.push_str("\\r"),
            '\t' => aus.push_str("\\t"),
            '\u{8}' => aus.push_str("\\b"),
            '\u{c}' => aus.push_str("\\f"),
            c if c.is_ascii() && !c.is_ascii_control() => aus.push(c),
            c => {
                let mut einheiten = [0u16; 2];
                for e in c.encode_utf16(&mut einheiten) {
                    aus.push_str(&format!("\\u{e:04x}"));
                }
            }
        }
    }
    aus.push('"');
}

impl<'de> Deserialize<'de> for Json {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        d.deserialize_any(JsonBesucher)
    }
}

struct JsonBesucher;

impl<'de> Visitor<'de> for JsonBesucher {
    type Value = Json;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("einen JSON-Wert")
    }

    fn visit_bool<E: de::Error>(self, v: bool) -> Result<Json, E> {
        Ok(Json::Wahrheit(v))
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Json, E> {
        Ok(Json::Zahl(v.to_string()))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Json, E> {
        Ok(Json::Zahl(v.to_string()))
    }

    fn visit_f64<E: de::Error>(self, v: f64) -> Result<Json, E> {
        serde_json::Number::from_f64(v)
            .map(|n| Json::Zahl(n.to_string()))
            .ok_or_else(|| E::custom("Zahl"))
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Json, E> {
        Ok(Json::Text(v.to_string()))
    }

    fn visit_string<E: de::Error>(self, v: String) -> Result<Json, E> {
        Ok(Json::Text(v))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_none<E: de::Error>(self) -> Result<Json, E> {
        Ok(Json::Null)
    }

    fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Json, D::Error> {
        Json::deserialize(d)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut s: A) -> Result<Json, A::Error> {
        let mut liste = Vec::new();
        while let Some(w) = s.next_element::<Json>()? {
            liste.push(w);
        }
        Ok(Json::Liste(liste))
    }

    /// Doppelte Schlüssel wie Pythons `json.loads`: der letzte Wert gilt, an der Stelle des ersten.
    fn visit_map<A: MapAccess<'de>>(self, mut m: A) -> Result<Json, A::Error> {
        let mut paare: Vec<(String, Json)> = Vec::new();
        while let Some((k, w)) = m.next_entry::<String, Json>()? {
            match paare.iter_mut().find(|(alt, _)| *alt == k) {
                Some(paar) => paar.1 = w,
                None => paare.push((k, w)),
            }
        }
        Ok(Json::Objekt(paare))
    }
}

/// Warum eine Datei nicht eingespielt werden kann; der Text nennt nie den Inhalt der Datei.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dateifehler(pub String);

impl fmt::Display for Dateifehler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Der Inhalt einer Karte, wie er gespeichert wird (`create_karteikarte`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Karteninhalt {
    pub begriff: String,
    pub definition: String,
    pub beispiele: String,
    pub beispiel_json: Json,
    pub zusatz_label: String,
    pub zusatz_wert: String,
    pub zusatz_json: Json,
    pub tags: Json,
    pub seite: String,
}

/// Ein Block der Datei; die Karten in der Reihenfolge der Datei, doppelte Begriffe inbegriffen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockangaben {
    pub name: String,
    pub beschreibung: String,
    pub bidirektional: bool,
    pub karten: Vec<Karteninhalt>,
}

/// Eine Unit der Datei („Kapitel“).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kapitelangaben {
    pub name: String,
    pub beschreibung: String,
    pub bloecke: Vec<Blockangaben>,
}

/// Die Angaben zum Buch (`meta`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buchangaben {
    pub fach: String,
    pub lehrwerk: String,
    /// `str(band)`, leer, wenn nicht angegeben.
    pub band: String,
    pub klasse: Option<i64>,
    pub verlag: String,
    /// Liste der Sprachen (leer, wenn nicht angegeben).
    pub sprachen: Json,
}

/// Eine gelesene und geprüfte Datei.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lerninhalt {
    pub buch: Buchangaben,
    /// `felder` (Objekt), so gespeichert in `feld_konfiguration` jedes Blocks.
    pub felder: Json,
    pub kapitel: Vec<Kapitelangaben>,
}

impl Lerninhalt {
    /// Alle Karteneinträge der Datei (mit doppelten Begriffen).
    pub fn anzahl_eintraege(&self) -> usize {
        self.kapitel
            .iter()
            .flat_map(|k| &k.bloecke)
            .map(|b| b.karten.len())
            .sum()
    }
}

/// Längen der Spalten im Django-Schema (`max_length`, in Zeichen).
const LAENGE_FACH: usize = 50;
const LAENGE_NAME: usize = 100;
const LAENGE_BAND: usize = 20;
const LAENGE_BEGRIFF: usize = 500;
const LAENGE_ZUSATZ_LABEL: usize = 50;
const LAENGE_SEITE: usize = 20;
/// Jahrgangsstufen laut Schema.
const KLASSEN: std::ops::RangeInclusive<i64> = 5..=13;

fn validierung(text: impl Into<String>) -> Dateifehler {
    Dateifehler(format!("Validierungsfehler: {}", text.into()))
}

fn feld<'a>(objekt: &'a [(String, Json)], name: &str) -> Option<&'a Json> {
    objekt.iter().find(|(k, _)| k == name).map(|(_, w)| w)
}

/// Ein Pflichttext: nicht leer (nach Leerzeichen), höchstens `laenge` Zeichen.
fn pflichttext(w: &Json, stelle: &str, laenge: usize) -> Result<String, Dateifehler> {
    match w {
        Json::Text(t) if t.trim().is_empty() => Err(validierung(format!("{stelle} ist leer"))),
        Json::Text(t) if t.chars().count() > laenge => Err(validierung(format!(
            "{stelle} ist länger als {laenge} Zeichen"
        ))),
        Json::Text(t) => Ok(t.clone()),
        _ => Err(validierung(format!("{stelle} muss Text sein"))),
    }
}

/// Ein freier Text; fehlt er (oder ist `null`), ist er leer.
fn freitext(w: Option<&Json>, stelle: &str, laenge: Option<usize>) -> Result<String, Dateifehler> {
    match w {
        None | Some(Json::Null) => Ok(String::new()),
        Some(Json::Text(t)) => match laenge {
            Some(n) if t.chars().count() > n => {
                Err(validierung(format!("{stelle} ist länger als {n} Zeichen")))
            }
            _ => Ok(t.clone()),
        },
        Some(_) => Err(validierung(format!("{stelle} muss Text sein"))),
    }
}

/// Text oder ganze Zahl (`band`, `seite`) als `str(wert)`; fehlt er, ist er leer.
fn text_oder_zahl(w: Option<&Json>, stelle: &str, laenge: usize) -> Result<String, Dateifehler> {
    let text = match w {
        None | Some(Json::Null) => return Ok(String::new()),
        Some(Json::Text(t)) => t.clone(),
        Some(Json::Zahl(z)) if z.parse::<i64>().is_ok() => z.clone(),
        Some(_) => {
            return Err(validierung(format!(
                "{stelle} muss Text oder eine ganze Zahl sein"
            )));
        }
    };
    if text.chars().count() > laenge {
        return Err(validierung(format!(
            "{stelle} ist länger als {laenge} Zeichen"
        )));
    }
    Ok(text)
}

/// Ein Objekt, dessen Werte Text oder Zahlen sind (`beispiel`, `zusatz`).
fn flaches_objekt(w: &Json, stelle: &str) -> Result<Vec<(String, Json)>, Dateifehler> {
    let Json::Objekt(o) = w else {
        return Err(validierung(format!("{stelle} muss ein Objekt sein")));
    };
    if o.iter()
        .any(|(_, v)| !matches!(v, Json::Text(_) | Json::Zahl(_)))
    {
        return Err(validierung(format!(
            "{stelle}: Werte müssen Text oder Zahlen sein"
        )));
    }
    Ok(o.clone())
}

fn textliste(w: &Json, stelle: &str) -> Result<Json, Dateifehler> {
    match w {
        Json::Liste(l) if l.iter().all(|t| matches!(t, Json::Text(_))) => Ok(w.clone()),
        _ => Err(validierung(format!(
            "{stelle} muss eine Liste von Texten sein"
        ))),
    }
}

fn karte(w: &Json, stelle: &str) -> Result<Karteninhalt, Dateifehler> {
    let Json::Objekt(o) = w else {
        return Err(validierung(format!("{stelle}: muss ein Objekt sein")));
    };
    let Some(vorne) = feld(o, "vorne") else {
        return Err(validierung(format!("{stelle}: Fehlendes 'vorne' Feld")));
    };
    let Some(hinten) = feld(o, "hinten") else {
        return Err(validierung(format!("{stelle}: Fehlendes 'hinten' Feld")));
    };
    let begriff = pflichttext(vorne, &format!("{stelle}: 'vorne'"), LAENGE_BEGRIFF)?;
    let definition = pflichttext(hinten, &format!("{stelle}: 'hinten'"), usize::MAX)?;

    let (beispiele, beispiel_json) = match feld(o, "beispiel") {
        None | Some(Json::Null) => (String::new(), Json::objekt()),
        Some(Json::Text(t)) => (t.clone(), Json::objekt()),
        Some(w) => {
            let paare = flaches_objekt(w, &format!("{stelle}: 'beispiel'"))?;
            let text = paare
                .iter()
                .map(|(k, v)| format!("{k}: {}", v.python_str()))
                .collect::<Vec<_>>()
                .join(" / ");
            (text, Json::Objekt(paare))
        }
    };

    let zusatz = match feld(o, "zusatz") {
        None | Some(Json::Null) => Vec::new(),
        Some(w) => flaches_objekt(w, &format!("{stelle}: 'zusatz'"))?,
    };
    let (zusatz_label, zusatz_wert) = match zusatz.first() {
        Some((k, _)) if k.chars().count() > LAENGE_ZUSATZ_LABEL => {
            return Err(validierung(format!(
                "{stelle}: Name des ersten Zusatzfeldes ist länger als {LAENGE_ZUSATZ_LABEL} Zeichen"
            )));
        }
        Some((k, v)) => (k.clone(), v.python_str()),
        None => (String::new(), String::new()),
    };

    let tags = match feld(o, "tags") {
        None | Some(Json::Null) => Json::liste(),
        Some(Json::Text(t)) if t.is_empty() => Json::liste(),
        Some(Json::Text(t)) => Json::Liste(vec![Json::Text(t.clone())]),
        Some(w) => textliste(w, &format!("{stelle}: 'tags'"))?,
    };
    let seite = text_oder_zahl(
        feld(o, "seite"),
        &format!("{stelle}: 'seite'"),
        LAENGE_SEITE,
    )?;

    Ok(Karteninhalt {
        begriff,
        definition,
        beispiele,
        beispiel_json,
        zusatz_label,
        zusatz_wert,
        zusatz_json: Json::Objekt(zusatz),
        tags,
        seite,
    })
}

fn block(w: &Json, stelle: &str) -> Result<Blockangaben, Dateifehler> {
    let Json::Objekt(o) = w else {
        return Err(validierung(format!("{stelle}: muss ein Objekt sein")));
    };
    let Some(name) = feld(o, "name") else {
        return Err(validierung(format!("{stelle}: Fehlendes 'name' Feld")));
    };
    let Some(karten) = feld(o, "karten") else {
        return Err(validierung(format!("{stelle}: Fehlendes 'karten' Feld")));
    };
    let Json::Liste(karten) = karten else {
        return Err(validierung(format!(
            "{stelle}: 'karten' muss eine Liste sein"
        )));
    };
    if karten.is_empty() {
        return Err(validierung(format!(
            "{stelle}: Mindestens 1 Karte(n) erforderlich"
        )));
    }
    let name = pflichttext(name, &format!("{stelle}: 'name'"), LAENGE_NAME)?;
    let beschreibung = freitext(
        feld(o, "beschreibung"),
        &format!("{stelle}: 'beschreibung'"),
        None,
    )?;
    let bidirektional = match feld(o, "bidirektional") {
        None => true,
        Some(Json::Wahrheit(b)) => *b,
        Some(_) => {
            return Err(validierung(format!(
                "{stelle}: 'bidirektional' muss true oder false sein"
            )));
        }
    };
    let karten = karten
        .iter()
        .enumerate()
        .map(|(k, w)| karte(w, &format!("{stelle}, Karte {k}")))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Blockangaben {
        name,
        beschreibung,
        bidirektional,
        karten,
    })
}

fn kapitel(w: &Json, i: usize) -> Result<Kapitelangaben, Dateifehler> {
    let stelle = format!("Unit {i}");
    let Json::Objekt(o) = w else {
        return Err(validierung(format!("{stelle}: muss ein Objekt sein")));
    };
    let Some(name) = feld(o, "name") else {
        return Err(validierung(format!("{stelle}: Fehlendes 'name' Feld")));
    };
    let Some(bloecke) = feld(o, "bloecke") else {
        return Err(validierung(format!("{stelle}: Fehlendes 'bloecke' Feld")));
    };
    let Json::Liste(bloecke) = bloecke else {
        return Err(validierung(format!(
            "{stelle}: 'bloecke' muss eine Liste sein"
        )));
    };
    let name = pflichttext(name, &format!("{stelle}: 'name'"), LAENGE_NAME)?;
    let beschreibung = freitext(
        feld(o, "beschreibung"),
        &format!("{stelle}: 'beschreibung'"),
        None,
    )?;
    let bloecke = bloecke
        .iter()
        .enumerate()
        .map(|(j, w)| block(w, &format!("{stelle}, Block {j}")))
        .collect::<Result<Vec<_>, _>>()?;
    for (j, b) in bloecke.iter().enumerate() {
        if bloecke[..j].iter().any(|frueher| frueher.name == b.name) {
            return Err(validierung(format!(
                "{stelle}, Block {j}: Der Name kommt in dieser Unit schon vor"
            )));
        }
    }
    Ok(Kapitelangaben {
        name,
        beschreibung,
        bloecke,
    })
}

fn buch(meta: &Json) -> Result<Buchangaben, Dateifehler> {
    let Json::Objekt(m) = meta else {
        return Err(validierung("'meta' muss ein Objekt sein"));
    };
    let Some(fach) = feld(m, "fach") else {
        return Err(validierung("Fehlendes 'meta.fach' Feld"));
    };
    let Some(lehrwerk) = feld(m, "lehrwerk") else {
        return Err(validierung("Fehlendes 'meta.lehrwerk' Feld"));
    };
    let fach = pflichttext(fach, "'meta.fach'", LAENGE_FACH)?;
    let lehrwerk = pflichttext(lehrwerk, "'meta.lehrwerk'", LAENGE_NAME)?;
    // `str(band) if band else ""`: 0 und leerer Text sind kein Band.
    let band = match feld(m, "band") {
        Some(w) if !w.wahr() => String::new(),
        w => text_oder_zahl(w, "'meta.band'", LAENGE_BAND)?,
    };
    let klasse = match feld(m, "klasse") {
        None | Some(Json::Null) => None,
        Some(Json::Zahl(z)) => match z.parse::<i64>() {
            Ok(0) => None,
            Ok(k) if KLASSEN.contains(&k) => Some(k),
            _ => {
                return Err(validierung(format!(
                    "'meta.klasse' muss eine ganze Zahl von {} bis {} sein",
                    KLASSEN.start(),
                    KLASSEN.end()
                )));
            }
        },
        Some(_) => {
            return Err(validierung(format!(
                "'meta.klasse' muss eine ganze Zahl von {} bis {} sein",
                KLASSEN.start(),
                KLASSEN.end()
            )));
        }
    };
    let verlag = freitext(feld(m, "verlag"), "'meta.verlag'", Some(LAENGE_NAME))?;
    let sprachen = match feld(m, "sprachen") {
        None | Some(Json::Null) => Json::liste(),
        Some(w) => textliste(w, "'meta.sprachen'")?,
    };
    Ok(Buchangaben {
        fach,
        lehrwerk,
        band,
        klasse,
        verlag,
        sprachen,
    })
}

/// Liest und prüft eine hochgeladene Datei.
pub fn lesen(roh: &[u8]) -> Result<Lerninhalt, Dateifehler> {
    if roh.len() > GROESSTE_DATEI {
        return Err(Dateifehler(format!(
            "Die Datei ist größer als {} MB.",
            GROESSTE_DATEI / (1024 * 1024)
        )));
    }
    let roh = roh.strip_prefix(b"\xef\xbb\xbf").unwrap_or(roh);
    let Ok(text) = std::str::from_utf8(roh) else {
        return Err(Dateifehler(
            "Die Datei ist nicht in UTF-8 kodiert.".to_string(),
        ));
    };
    let wert: Json = serde_json::from_str(text).map_err(|e| {
        Dateifehler(format!(
            "Die Datei ist kein gültiges JSON (Zeile {}, Spalte {}).",
            e.line(),
            e.column()
        ))
    })?;
    let Json::Objekt(oben) = &wert else {
        return Err(validierung("Die Datei muss ein JSON-Objekt enthalten"));
    };
    let Some(meta) = feld(oben, "meta") else {
        return Err(validierung("Fehlendes 'meta' Feld"));
    };
    let Some(inhalt) = feld(oben, "inhalt") else {
        return Err(validierung("Fehlendes 'inhalt' Feld"));
    };
    let buch = buch(meta)?;
    let Json::Liste(inhalt) = inhalt else {
        return Err(validierung("'inhalt' muss eine Liste sein"));
    };
    if inhalt.is_empty() {
        return Err(validierung("'inhalt' darf nicht leer sein"));
    }
    let kapitel = inhalt
        .iter()
        .enumerate()
        .map(|(i, w)| kapitel(w, i))
        .collect::<Result<Vec<_>, _>>()?;
    for (i, k) in kapitel.iter().enumerate() {
        if kapitel[..i].iter().any(|frueher| frueher.name == k.name) {
            return Err(validierung(format!(
                "Unit {i}: Der Name kommt in der Datei schon vor"
            )));
        }
    }
    let felder = match feld(oben, "felder") {
        None | Some(Json::Null) => Json::objekt(),
        Some(w @ Json::Objekt(_)) => w.clone(),
        Some(_) => return Err(validierung("'felder' muss ein Objekt sein")),
    };
    Ok(Lerninhalt {
        buch,
        felder,
        kapitel,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn datei(karten: &str) -> String {
        format!(
            r#"{{"meta": {{"fach": "Englisch", "lehrwerk": "Green Line", "band": 1, "klasse": 5}},
               "felder": {{"vorne": "Englisch", "hinten": "Deutsch"}},
               "inhalt": [{{"name": "Unit 1", "bloecke": [{{"name": "Vokabeln 1", "karten": {karten}}}]}}]}}"#
        )
    }

    fn fehler(text: &str) -> String {
        lesen(text.as_bytes())
            .err()
            .map(|f| f.0)
            .unwrap_or_default()
    }

    #[test]
    fn gueltige_datei() {
        let l = lesen(
            datei(r#"[{"vorne": "house", "hinten": "Haus"}, {"vorne": "tree", "hinten": "Baum", "beispiel": "a big tree"}]"#)
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(l.buch.band, "1");
        assert_eq!(l.buch.klasse, Some(5));
        assert_eq!(
            l.felder.als_text(),
            r#"{"vorne": "Englisch", "hinten": "Deutsch"}"#
        );
        let b = &l.kapitel[0].bloecke[0];
        assert!(b.bidirektional);
        assert_eq!(b.karten[1].beispiele, "a big tree");
        assert_eq!(b.karten[1].beispiel_json, Json::objekt());
    }

    #[test]
    fn meldungen_wie_django_in_djangos_reihenfolge() {
        assert_eq!(
            fehler(r#"{"inhalt": []}"#),
            "Validierungsfehler: Fehlendes 'meta' Feld"
        );
        assert_eq!(
            fehler(r#"{"meta": {"fach": "E", "lehrwerk": "L"}}"#),
            "Validierungsfehler: Fehlendes 'inhalt' Feld"
        );
        assert_eq!(
            fehler(r#"{"meta": {"lehrwerk": "L"}, "inhalt": [{}]}"#),
            "Validierungsfehler: Fehlendes 'meta.fach' Feld"
        );
        assert_eq!(
            fehler(r#"{"meta": {"fach": "E", "lehrwerk": "L"}, "inhalt": []}"#),
            "Validierungsfehler: 'inhalt' darf nicht leer sein"
        );
        assert!(fehler(&datei("[]")).ends_with("Mindestens 1 Karte(n) erforderlich"));
        assert!(fehler(&datei(r#"[{"vorne": "x"}]"#)).ends_with("Fehlendes 'hinten' Feld"));
        assert_eq!(
            fehler(&datei(r#"[{"hinten": "x"}]"#)),
            "Validierungsfehler: Unit 0, Block 0, Karte 0: Fehlendes 'vorne' Feld"
        );
    }

    #[test]
    fn streng_bei_typen_und_laengen_ohne_inhalt_in_der_meldung() {
        let f = fehler(&datei(r#"[{"vorne": 7, "hinten": "geheim"}]"#));
        assert_eq!(
            f,
            "Validierungsfehler: Unit 0, Block 0, Karte 0: 'vorne' muss Text sein"
        );
        let lang = "x".repeat(501);
        let f = fehler(&datei(&format!(
            r#"[{{"vorne": "{lang}", "hinten": "y"}}]"#
        )));
        assert!(f.ends_with("'vorne' ist länger als 500 Zeichen"), "{f}");
        assert!(!f.contains("xxx"));
        assert!(
            fehler(&datei(r#"[{"vorne": "a", "hinten": "b", "seite": [1]}]"#))
                .ends_with("'seite' muss Text oder eine ganze Zahl sein")
        );
        assert!(
            fehler(&datei(
                r#"[{"vorne": "a", "hinten": "b", "zusatz": {"x": {"y": 1}}}]"#
            ))
            .ends_with("Werte müssen Text oder Zahlen sein")
        );
        assert!(
            fehler(&datei(r#"[{"vorne": "a", "hinten": "b", "zusatz": "x"}]"#))
                .ends_with("'zusatz' muss ein Objekt sein")
        );
        assert!(fehler(r#"{"meta": {"fach": "E", "lehrwerk": "L", "klasse": 99}, "inhalt": [{"name": "U", "bloecke": []}]}"#)
            .contains("'meta.klasse'"));
        assert_eq!(
            fehler("[1, 2]"),
            "Validierungsfehler: Die Datei muss ein JSON-Objekt enthalten"
        );
    }

    #[test]
    fn kein_json_und_kein_utf8() {
        let f = fehler(r#"{"meta": geheim}"#);
        assert!(
            f.starts_with("Die Datei ist kein gültiges JSON (Zeile 1"),
            "{f}"
        );
        assert!(!f.contains("geheim"));
        assert_eq!(
            lesen(b"{\"a\": \"\xe4\"}").err().map(|f| f.0),
            Some("Die Datei ist nicht in UTF-8 kodiert.".to_string())
        );
        let tief = "[".repeat(200) + &"]".repeat(200);
        assert!(fehler(&tief).starts_with("Die Datei ist kein gültiges JSON"));
        let gross = vec![b' '; GROESSTE_DATEI + 1];
        assert!(lesen(&gross).is_err());
    }

    #[test]
    fn doppelte_namen_von_unit_und_block_abgewiesen() {
        let f = fehler(
            r#"{"meta": {"fach": "E", "lehrwerk": "L"}, "inhalt": [
                {"name": "U", "bloecke": [{"name": "B", "karten": [{"vorne": "a", "hinten": "b"}]},
                                          {"name": "B", "karten": [{"vorne": "a", "hinten": "b"}]}]}]}"#,
        );
        assert_eq!(
            f,
            "Validierungsfehler: Unit 0, Block 1: Der Name kommt in dieser Unit schon vor"
        );
        let f = fehler(
            r#"{"meta": {"fach": "E", "lehrwerk": "L"}, "inhalt": [
                {"name": "U", "bloecke": []}, {"name": "U", "bloecke": []}]}"#,
        );
        assert_eq!(
            f,
            "Validierungsfehler: Unit 1: Der Name kommt in der Datei schon vor"
        );
    }

    #[test]
    fn beispiel_und_zusatz_wie_django() {
        let l = lesen(
            datei(r#"[{"vorne": "go", "hinten": "gehen", "beispiel": {"en": "I go", "de": "ich gehe"},
                       "zusatz": {"Simple Past": "went", "Partizip": "gone"}, "tags": "verb", "seite": 12}]"#)
                .as_bytes(),
        )
        .unwrap();
        let k = &l.kapitel[0].bloecke[0].karten[0];
        assert_eq!(k.beispiele, "en: I go / de: ich gehe");
        assert_eq!(
            k.beispiel_json.als_text(),
            r#"{"en": "I go", "de": "ich gehe"}"#
        );
        assert_eq!(
            (k.zusatz_label.as_str(), k.zusatz_wert.as_str()),
            ("Simple Past", "went")
        );
        assert_eq!(
            k.zusatz_json.als_text(),
            r#"{"Simple Past": "went", "Partizip": "gone"}"#
        );
        assert_eq!(k.tags.als_text(), r#"["verb"]"#);
        assert_eq!(k.seite, "12");
    }

    #[test]
    fn json_text_wie_python() {
        let w: Json =
            serde_json::from_str(r#"{"ä": ["a\"b", 1, 1.5, true, null], "z": "😀\n"}"#).unwrap();
        assert_eq!(
            w.als_text(),
            r#"{"\u00e4": ["a\"b", 1, 1.5, true, null], "z": "\ud83d\ude00\n"}"#
        );
        assert_eq!(Json::aus_text(&w.als_text()), w);
        let doppelt: Json = serde_json::from_str(r#"{"a": 1, "b": 2, "a": 3}"#).unwrap();
        assert_eq!(doppelt.als_text(), r#"{"a": 3, "b": 2}"#);
    }

    #[test]
    fn beispieldateien_des_schemas_sind_gueltig() {
        for datei in [
            include_str!("../../../docs/input/json/schema/beispiel_chemie.json"),
            include_str!("../../../docs/input/json/schema/beispiel_franzoesisch.json"),
        ] {
            assert!(lesen(datei.as_bytes()).is_ok());
        }
    }
}
