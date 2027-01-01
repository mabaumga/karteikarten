//! Prüft eingetippte Antworten gegen die Lösung einer Karte, portiert aus
//! `services/antwortpruefung.py`.
//!
//! Nachsichtig bei allem, was kein Vokabelwissen ist (Groß- und Kleinschreibung, Leerzeichen,
//! Satzzeichen am Rand, Klammerzusätze), streng bei allem anderen. Zwei Sonderfälle:
//! **Alternativen** („gehen, laufen“, „der Hund / das Tier“, „A oder B“) zählen je für sich;
//! fehlende **Akzente und Artikel** ergeben [`Ergebnis::Fast`], das als richtig verbucht wird.
//!
//! Die Regex-Muster des Originals sind hier ausgeschrieben; `\w` ist wie in Python
//! „alphanumerisch oder Unterstrich“ (`char::is_alphanumeric`), `\s` ist `char::is_whitespace`.

use std::collections::HashSet;

use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::canonical_combining_class;

/// Das Ergebnis der Prüfung.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ergebnis {
    Richtig,
    /// Nur ein Detail daneben (Akzent, Artikel); zählt als richtig, die Oberfläche zeigt die
    /// genaue Lösung.
    Fast,
    Falsch,
}

impl Ergebnis {
    /// Der Wert, den die API meldet (`"richtig"`, `"fast"`, `"falsch"`).
    pub fn schluessel(self) -> &'static str {
        match self {
            Ergebnis::Richtig => "richtig",
            Ergebnis::Fast => "fast",
            Ergebnis::Falsch => "falsch",
        }
    }

    /// Wird die Antwort als richtig verbucht?
    pub fn zaehlt_als_richtig(self) -> bool {
        match self {
            Ergebnis::Richtig | Ergebnis::Fast => true,
            Ergebnis::Falsch => false,
        }
    }
}

/// Artikel der drei Unterrichtssprachen; fehlt er, ist die Vokabel trotzdem gewusst.
const ARTIKEL: [&str; 16] = [
    "der", "die", "das", "ein", "eine", // Deutsch
    "le", "la", "les", "l", "un", "une", "des", // Französisch
    "the", "a", "an", "to", // Englisch, „to“ als Infinitiv
];

fn ist_wortzeichen(z: char) -> bool {
    z.is_alphanumeric() || z == '_'
}

fn ist_apostroph(z: char) -> bool {
    matches!(z, '\u{0027}' | '\u{2019}' | '\u{02bc}')
}

/// `\([^)]*\)` durch ein Leerzeichen ersetzen: von jeder `(` bis zur nächsten `)`.
fn ohne_klammerzusatz(text: &str) -> String {
    let mut aus = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(auf) = rest.find('(') {
        let Some(zu) = rest[auf..].find(')') else {
            break;
        };
        aus.push_str(&rest[..auf]);
        aus.push(' ');
        rest = &rest[auf + zu + 1..];
    }
    aus.push_str(rest);
    aus
}

/// Auf das reduzieren, was die Vokabel ausmacht (`_normalisieren`).
fn normalisieren(text: &str) -> String {
    let ohne_apostroph: String = text
        .chars()
        .map(|z| if ist_apostroph(z) { ' ' } else { z })
        .collect();
    let ohne_klammern = ohne_klammerzusatz(&ohne_apostroph);
    let kompakt = ohne_klammern
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let rand = kompakt.trim_matches(|z: char| !ist_wortzeichen(z));
    caseless::default_case_fold_str(rand)
}

fn ohne_akzente(text: &str) -> String {
    text.nfkd()
        .filter(|z| canonical_combining_class(*z) == 0)
        .collect()
}

/// Teilt eine Lösung an `/`, `;`, `,` und am Wort „oder“ (`\s*(?:[/;,]|\boder\b)\s*`).
fn alternativen(loesung: &str) -> Vec<&str> {
    let zeichen: Vec<(usize, char)> = loesung.char_indices().collect();
    let mut teile = Vec::new();
    let mut anfang = 0;
    let mut i = 0;
    while i < zeichen.len() {
        let (pos, z) = zeichen[i];
        if matches!(z, '/' | ';' | ',') {
            teile.push(&loesung[anfang..pos]);
            anfang = pos + z.len_utf8();
            i += 1;
            continue;
        }
        let davor_grenze = i == 0 || !ist_wortzeichen(zeichen[i - 1].1);
        if davor_grenze && loesung[pos..].starts_with("oder") {
            let ende = pos + "oder".len();
            let danach_grenze = loesung[ende..]
                .chars()
                .next()
                .is_none_or(|n| !ist_wortzeichen(n));
            if danach_grenze {
                teile.push(&loesung[anfang..pos]);
                anfang = ende;
                i += 4;
                continue;
            }
        }
        i += 1;
    }
    teile.push(&loesung[anfang..]);
    teile
}

/// Alle akzeptierten Schreibweisen: die ganze Lösung und ihre Alternativen.
fn varianten(loesung: &str) -> HashSet<String> {
    std::iter::once(normalisieren(loesung))
        .chain(alternativen(loesung).into_iter().map(normalisieren))
        .filter(|v| !v.is_empty())
        .collect()
}

fn ohne_artikel(text: &str) -> &str {
    match text.split_once(' ') {
        Some((erstes, rest)) if !rest.is_empty() && ARTIKEL.contains(&erstes) => rest,
        _ => text,
    }
}

/// Die Vokabel ohne die Details, die den Sinn nicht ändern.
fn kern(text: &str) -> String {
    ohne_artikel(&ohne_akzente(text)).to_string()
}

/// Vergleicht Eingabe und Lösung (`pruefe_antwort`).
pub fn pruefe_antwort(eingabe: &str, loesung: &str) -> Ergebnis {
    let eingegeben = normalisieren(eingabe);
    if eingegeben.is_empty() {
        return Ergebnis::Falsch;
    }
    let varianten = varianten(loesung);
    if varianten.contains(&eingegeben) {
        return Ergebnis::Richtig;
    }
    let eingabe_kern = kern(&eingegeben);
    if varianten.iter().any(|v| kern(v) == eingabe_kern) {
        return Ergebnis::Fast;
    }
    Ergebnis::Falsch
}

#[cfg(test)]
mod tests {
    use super::Ergebnis::*;
    use super::*;

    #[test]
    fn faelle_aus_den_http_szenarien() {
        for (eingabe, loesung, erwartet) in [
            ("der Hund", "der Hund", Richtig),
            ("DER HUND", "der Hund", Richtig),
            ("Hund", "der Hund", Fast),
            ("Katze", "der Hund", Falsch),
            ("", "der Hund", Falsch),
            ("Hund", "Hund", Richtig),
            ("le cafe", "le café", Fast),
            ("café", "le café", Fast),
            ("laufen", "laufen, gehen", Richtig),
            ("gehen", "laufen, gehen", Richtig),
        ] {
            assert_eq!(
                pruefe_antwort(eingabe, loesung),
                erwartet,
                "{eingabe} / {loesung}"
            );
        }
    }

    #[test]
    fn klammern_rand_und_leerzeichen_zaehlen_nicht() {
        assert_eq!(
            pruefe_antwort("  gehen!  ", "gehen (ging, gegangen)"),
            Richtig
        );
        assert_eq!(pruefe_antwort("das   Tier", "der Hund / das Tier"), Richtig);
        assert_eq!(pruefe_antwort("Hund", "Hund oder Köter"), Richtig);
        assert_eq!(pruefe_antwort("Köter", "Hund oder Köter"), Richtig);
        assert_eq!(pruefe_antwort("Moder", "Moder"), Richtig);
        assert_eq!(pruefe_antwort("M", "Moder"), Falsch);
    }

    #[test]
    fn apostroph_trennt_den_artikel() {
        assert_eq!(pruefe_antwort("l eleve", "l'élève"), Fast);
        assert_eq!(pruefe_antwort("élève", "l’élève"), Fast);
        assert_eq!(pruefe_antwort("l'élève", "l'élève"), Richtig);
    }

    #[test]
    fn casefold_wie_python() {
        assert_eq!(pruefe_antwort("STRASSE", "Straße"), Richtig);
    }

    #[test]
    fn nur_satzzeichen_ist_falsch() {
        assert_eq!(pruefe_antwort("?!", "Haus"), Falsch);
        assert_eq!(pruefe_antwort("Haus", "(nur Klammer)"), Falsch);
    }

    #[test]
    fn alternativen_teilen_wie_das_muster() {
        assert_eq!(
            alternativen("a, b/c;d oder e"),
            vec!["a", " b", "c", "d ", " e"]
        );
        assert_eq!(alternativen("Moder"), vec!["Moder"]);
        assert_eq!(alternativen("oder"), vec!["", ""]);
    }
    #[test]
    fn gegen_die_python_fassung_abgeglichen() {
        // Erwartung je Fall aus `services/antwortpruefung.py` (Python 3.15, 24.12.2026).
        for (eingabe, loesung, erwartet) in [
            ("to go", "go", Fast),
            ("go", "to go", Fast),
            ("the", "the", Richtig),
            ("Oder", "Hund Oder Katze", Falsch),
            ("Katze", "Hund Oder Katze", Falsch),
            ("Katze", "Hundoder Katze", Falsch),
            ("\u{fb01}sh", "fish", Richtig),
            ("a (b", "a (b", Richtig),
            ("x", "a (b) c (d", Falsch),
            ("Cafe\u{301}", "café", Fast),
            ("un chat", "le chat", Fast),
            ("chat", "le chat", Fast),
        ] {
            assert_eq!(
                pruefe_antwort(eingabe, loesung),
                erwartet,
                "{eingabe} / {loesung}"
            );
        }
    }
}
