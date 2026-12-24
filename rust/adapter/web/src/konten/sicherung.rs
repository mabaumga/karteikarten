//! Das Dateiformat der Sicherung (`JSONExporter` der Django-Fassung): je Buch ein Dokument mit
//! `meta`, `felder` und `inhalt`, so wie der JSON-Import es wieder liest. Schlüsselreihenfolge und
//! Einrückung (2 Leerzeichen, Umlaute unverändert) wie `json.dump(..., indent=2,
//! ensure_ascii=False)`.

use karteikarten_domain::ports::{Exportbuch, Offlinekarte};
use serde_json::{Map, Value, json};

/// Pythons Wahrheitswert eines JSON-Werts: leer, 0, `false` und `null` sind falsch.
fn wahr(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

/// Ein gespeichertes JSON-Feld; kaputter Text zählt als leer.
fn json_feld(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or(Value::Null)
}

fn karte(k: &Offlinekarte) -> Value {
    let mut m = Map::new();
    m.insert("vorne".into(), json!(k.begriff));
    m.insert("hinten".into(), json!(k.definition));
    let beispiel = json_feld(&k.beispiel_json);
    if wahr(&beispiel) {
        m.insert("beispiel".into(), beispiel);
    } else if !k.beispiele.is_empty() {
        m.insert("beispiel".into(), json!(k.beispiele));
    }
    let zusatz = json_feld(&k.zusatz_json);
    if wahr(&zusatz) {
        m.insert("zusatz".into(), zusatz);
    } else if !k.zusatz_label.is_empty() && !k.zusatz_wert.is_empty() {
        m.insert(
            "zusatz".into(),
            json!({ k.zusatz_label.clone(): k.zusatz_wert }),
        );
    }
    let tags = json_feld(&k.tags);
    if wahr(&tags) {
        m.insert("tags".into(), tags);
    }
    if !k.seite.is_empty() {
        m.insert("seite".into(), json!(k.seite));
    }
    Value::Object(m)
}

/// `export_lehrwerk`; `export_datum` ist die lokale Zeit als ISO-Text.
pub fn buch(b: &Exportbuch, export_datum: &str) -> Value {
    let sprachen = json_feld(&b.sprachen);
    let mut meta = Map::new();
    meta.insert(
        "fach".into(),
        json!(b.schulfach.clone().unwrap_or_default()),
    );
    meta.insert("lehrwerk".into(), json!(b.name));
    meta.insert("verlag".into(), json!(b.verlag));
    meta.insert(
        "sprachen".into(),
        if wahr(&sprachen) { sprachen } else { json!([]) },
    );
    meta.insert("version".into(), json!("1.0"));
    meta.insert("quelle".into(), json!("Karteikarten-Backup"));
    meta.insert("export_datum".into(), json!(export_datum));
    if !b.band.is_empty() {
        meta.insert("band".into(), json!(b.band));
    }
    if let Some(stufe) = b.jahrgangsstufe {
        meta.insert("klasse".into(), json!(stufe));
    }
    // Die Felder stammen vom ersten Block des ersten Kapitels, wie in Django.
    let felder = b
        .kapitel
        .first()
        .and_then(|k| k.bloecke.first())
        .map(|bl| json_feld(&bl.feld_konfiguration))
        .filter(wahr)
        .unwrap_or_else(|| json!({}));
    let inhalt: Vec<Value> = b
        .kapitel
        .iter()
        .map(|k| {
            let mut u = Map::new();
            u.insert("name".into(), json!(k.name));
            if !k.beschreibung.is_empty() {
                u.insert("beschreibung".into(), json!(k.beschreibung));
            }
            let bloecke: Vec<Value> = k
                .bloecke
                .iter()
                .map(|bl| {
                    let mut m = Map::new();
                    m.insert("name".into(), json!(bl.name));
                    if !bl.beschreibung.is_empty() {
                        m.insert("beschreibung".into(), json!(bl.beschreibung));
                    }
                    m.insert("bidirektional".into(), json!(bl.bidirektional));
                    m.insert(
                        "karten".into(),
                        Value::Array(bl.karten.iter().map(karte).collect()),
                    );
                    Value::Object(m)
                })
                .collect();
            u.insert("bloecke".into(), Value::Array(bloecke));
            Value::Object(u)
        })
        .collect();
    json!({"meta": Value::Object(meta), "felder": felder, "inhalt": inhalt})
}

/// Der Dateiinhalt (eingerückt, ohne Zeilenumbruch am Ende wie `json.dump`).
pub fn text(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use karteikarten_domain::id::{KarteId, LernblockId};
    use karteikarten_domain::ports::{Exportblock, Exportkapitel};

    fn eine_karte() -> Offlinekarte {
        Offlinekarte {
            id: KarteId::from_trusted(1),
            lernblock: LernblockId::from_trusted(1),
            begriff: "Haus".into(),
            definition: "house".into(),
            beispiele: "Das Haus ist groß.".into(),
            beispiel_json: "{}".into(),
            zusatz_label: "Plural".into(),
            zusatz_wert: "Häuser".into(),
            zusatz_json: "{}".into(),
            tags: "[]".into(),
            seite: String::new(),
        }
    }

    #[test]
    fn karte_mit_rueckfall_auf_die_alten_felder() {
        let v = karte(&eine_karte());
        assert_eq!(
            v,
            json!({"vorne": "Haus", "hinten": "house", "beispiel": "Das Haus ist groß.",
                   "zusatz": {"Plural": "Häuser"}})
        );
    }

    #[test]
    fn buch_im_format_des_importers() {
        let b = Exportbuch {
            name: "Green Line".into(),
            band: "2".into(),
            verlag: String::new(),
            sprachen: "[\"en\",\"de\"]".into(),
            schulfach: Some("Englisch".into()),
            jahrgangsstufe: Some(6),
            kapitel: vec![Exportkapitel {
                name: "Unit 1".into(),
                beschreibung: String::new(),
                bloecke: vec![Exportblock {
                    name: "Words".into(),
                    beschreibung: String::new(),
                    bidirektional: true,
                    feld_konfiguration: "{\"vorderseite\":\"Wort\"}".into(),
                    karten: vec![eine_karte()],
                }],
            }],
        };
        let v = buch(&b, "2026-12-24T09:00:00");
        assert_eq!(v["meta"]["klasse"], 6);
        assert_eq!(v["meta"]["band"], "2");
        assert_eq!(v["felder"], json!({"vorderseite": "Wort"}));
        assert_eq!(v["inhalt"][0]["bloecke"][0]["bidirektional"], true);
        assert!(v["inhalt"][0].get("beschreibung").is_none());
        assert!(text(&v).contains("\n  \"meta\""));
    }
}
