//! Benutzerverwaltung und Sicherung (Paket 5e, KK-36): Regeln wie `benutzer_*` und `backup_*` in
//! `views.py` und `JSONExporter`. Der Web-Adapter prüft vorher die Mitarbeiterrolle, hasht die
//! Kennwörter (`chassis-zugang`) und schreibt die Dateien.

use unicode_normalization::UnicodeNormalization;

use crate::id::BenutzerId;
use crate::ports::{
    Bestaende, Ergebnis, Exportbuch, Konto, Kontoaenderung, Kontoanlage, Kontodaten, Umwelt,
};

/// Die Fehlertexte der Django-Fassung, wörtlich (Umlaute dort als `ae`/`oe`/`ue`).
pub const NAME_FEHLT: &str = "Benutzername ist erforderlich.";
pub const NAME_VERGEBEN: &str = "Benutzername existiert bereits.";
pub const KENNWORT_FEHLT: &str = "Passwort ist erforderlich.";
pub const KENNWORT_ZU_KURZ: &str = "Passwort muss mindestens 6 Zeichen haben.";
pub const SELBST_LOESCHEN: &str = "Du kannst dich nicht selbst loeschen.";

/// Mindestlänge eines Kennworts in Zeichen (Python `len`).
pub const MINDESTLAENGE: usize = 6;

/// Das Formular, wie es ankommt (`request.POST`, noch ungetrimmt).
#[derive(Debug, Clone, Default)]
pub struct Kontoformular {
    pub benutzername: String,
    pub vorname: String,
    pub nachname: String,
    pub email: String,
    /// `password` beim Anlegen, `reset_password` beim Bearbeiten.
    pub kennwort: String,
    pub mitarbeiter: bool,
    pub aktiv: bool,
}

/// Wie `User.normalize_email`: der Teil nach dem letzten `@` wird kleingeschrieben.
fn email_normalisiert(email: &str) -> String {
    match email.trim().rsplit_once('@') {
        Some((name, domain)) => format!("{name}@{}", domain.to_lowercase()),
        None => email.trim().to_string(),
    }
}

/// Die Liste der Konten.
pub async fn konten<B: Bestaende>(b: &B) -> Ergebnis<Vec<Konto>> {
    b.konten().await
}

pub async fn konto<B: Bestaende>(b: &B, id: BenutzerId) -> Ergebnis<Option<Konto>> {
    b.konto_mit_statistik(id).await
}

/// `benutzer_erstellen`: die Fehler der Eingabe in der Reihenfolge der Django-Fassung; leer
/// heißt gültig.
pub async fn anlegen_pruefen<B: Bestaende>(
    b: &B,
    f: &Kontoformular,
) -> Ergebnis<Vec<&'static str>> {
    let mut fehler = Vec::new();
    let name = f.benutzername.trim();
    if name.is_empty() {
        fehler.push(NAME_FEHLT);
    } else if b.benutzername_vergeben(name).await? {
        fehler.push(NAME_VERGEBEN);
    }
    fehler.extend(kennwort_fehler(f.kennwort.trim(), true));
    Ok(fehler)
}

/// Kennwortregeln: beim Anlegen ist es Pflicht, beim Zurücksetzen nur, wenn es angegeben ist.
fn kennwort_fehler(kennwort: &str, pflicht: bool) -> Vec<&'static str> {
    if kennwort.is_empty() {
        if pflicht {
            vec![KENNWORT_FEHLT]
        } else {
            Vec::new()
        }
    } else if kennwort.chars().count() < MINDESTLAENGE {
        vec![KENNWORT_ZU_KURZ]
    } else {
        Vec::new()
    }
}

/// Legt das Konto an (`create_user`, Name nach NFKC), mit Pflicht zum Kennwortwechsel.
/// `kennwort_hash` ist das gehashte, getrimmte Kennwort aus dem Formular.
pub async fn anlegen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    f: &Kontoformular,
    kennwort_hash: String,
) -> Ergebnis<Kontoanlage> {
    let daten = Kontodaten {
        benutzername: f.benutzername.trim().nfkc().collect(),
        vorname: f.vorname.trim().to_string(),
        nachname: f.nachname.trim().to_string(),
        email: email_normalisiert(&f.email),
        mitarbeiter: f.mitarbeiter,
        kennwort_hash,
    };
    b.konto_anlegen(&daten, u.jetzt()).await
}

/// `benutzer_bearbeiten`: die Fehler des neuen Kennworts (leer lassen ändert es nicht).
pub fn aendern_pruefen(f: &Kontoformular) -> Vec<&'static str> {
    kennwort_fehler(f.kennwort.trim(), false)
}

/// Ändert das Konto; `kennwort_hash` nur, wenn ein neues Kennwort angegeben war. `false`: das
/// Konto gibt es nicht.
pub async fn aendern<B: Bestaende>(
    b: &B,
    id: BenutzerId,
    f: &Kontoformular,
    kennwort_hash: Option<String>,
) -> Ergebnis<bool> {
    b.konto_aendern(
        id,
        &Kontoaenderung {
            vorname: f.vorname.trim().to_string(),
            nachname: f.nachname.trim().to_string(),
            email: f.email.trim().to_string(),
            mitarbeiter: f.mitarbeiter,
            aktiv: f.aktiv,
            kennwort_hash,
        },
    )
    .await
}

/// Was `benutzer_loeschen` getan hat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Loeschung {
    /// Das eigene Konto bleibt.
    Selbst,
    /// Gelöscht, mit dem Benutzernamen für die Meldung.
    Geloescht(String),
}

/// `benutzer_loeschen`: das eigene Konto nie; `None`, wenn es das Konto nicht gibt.
pub async fn loeschen<B: Bestaende>(
    b: &B,
    eigenes: BenutzerId,
    id: BenutzerId,
) -> Ergebnis<Option<Loeschung>> {
    let Some(k) = b.konto_mit_statistik(id).await? else {
        return Ok(None);
    };
    if id == eigenes {
        return Ok(Some(Loeschung::Selbst));
    }
    if b.konto_loeschen(id).await? {
        Ok(Some(Loeschung::Geloescht(k.benutzer.benutzername)))
    } else {
        Ok(None)
    }
}

// --- Sicherung -----------------------------------------------------------------------------

/// Eine Zeile der Übersicht „Aktuelle Daten“ (`lehrwerk_stats`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buchzeile {
    /// `str(lehrwerk)`: „Name Band 2“ oder „Name“.
    pub name: String,
    pub anzahl_units: usize,
    pub anzahl_karten: usize,
}

/// `str(lehrwerk)`.
pub fn buchname(name: &str, band: &str) -> String {
    if band.is_empty() {
        name.to_string()
    } else {
        format!("{name} Band {band}")
    }
}

/// Die Übersicht der Sicherungsseite: Bücher mit Karten und die Summe aller Karten.
pub async fn uebersicht<B: Bestaende>(b: &B) -> Ergebnis<(Vec<Buchzeile>, usize)> {
    let buecher = b.sicherungsinhalt().await?;
    let gesamt = buecher.iter().map(Exportbuch::anzahl_karten).sum();
    let zeilen = buecher
        .iter()
        .filter(|x| x.anzahl_karten() > 0)
        .map(|x| Buchzeile {
            name: buchname(&x.name, &x.band),
            anzahl_units: x.kapitel.len(),
            anzahl_karten: x.anzahl_karten(),
        })
        .collect();
    Ok((zeilen, gesamt))
}

/// Die Bücher mit mindestens einer Karte (leere überspringt die Sicherung).
pub async fn sicherungsinhalt<B: Bestaende>(b: &B) -> Ergebnis<Vec<Exportbuch>> {
    let mut buecher = b.sicherungsinhalt().await?;
    buecher.retain(|x| x.anzahl_karten() > 0);
    Ok(buecher)
}

/// `_sanitize_filename`: Umlaute und Sonderzeichen ersetzen, nur Buchstaben, Ziffern, `_` und `-`
/// behalten, klein schreiben.
pub fn dateiname_bereinigt(name: &str) -> String {
    let mut ergebnis = String::new();
    for c in name.chars() {
        match c {
            ' ' | '/' | '\\' | ':' => ergebnis.push('_'),
            '!' | '?' => {}
            '+' => ergebnis.push_str("plus"),
            'ä' => ergebnis.push_str("ae"),
            'ö' => ergebnis.push_str("oe"),
            'ü' => ergebnis.push_str("ue"),
            'ß' => ergebnis.push_str("ss"),
            'Ä' => ergebnis.push_str("Ae"),
            'Ö' => ergebnis.push_str("Oe"),
            'Ü' => ergebnis.push_str("Ue"),
            'é' | 'è' | 'ê' => ergebnis.push('e'),
            'à' | 'â' => ergebnis.push('a'),
            'ô' => ergebnis.push('o'),
            'î' => ergebnis.push('i'),
            'ç' => ergebnis.push('c'),
            _ => ergebnis.push(c),
        }
    }
    ergebnis
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
        .flat_map(char::to_lowercase)
        .collect()
}

/// Der Dateiname der Einzelsicherung eines Buchs (`backup_lehrwerk`) ohne Endung:
/// `name[_bandB][_klasseK]_zeitstempel`. Der Band geht roh ein wie in Django, nur Zeichen, die
/// einen Pfad aufmachen würden, werden zu `_`.
pub fn dateiname_buch(buch: &Exportbuch, zeitstempel: &str) -> String {
    let mut teile = vec![dateiname_bereinigt(&buch.name)];
    if !buch.band.is_empty() {
        let band: String = buch
            .band
            .chars()
            .map(|c| {
                if matches!(c, '/' | '\\' | '\0') {
                    '_'
                } else {
                    c
                }
            })
            .collect();
        teile.push(format!("band{band}"));
    }
    if let Some(stufe) = buch.jahrgangsstufe {
        teile.push(format!("klasse{stufe}"));
    }
    format!("{}_{zeitstempel}", teile.join("_"))
}

/// Der Dateiname der Gesamtsicherung ohne Endung.
pub fn dateiname_komplett(zeitstempel: &str) -> String {
    format!("karteikarten_komplett_{zeitstempel}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dateinamen_wie_django() {
        assert_eq!(dateiname_bereinigt("À plus! Größe+"), "à_plus_groesseplus");
        assert_eq!(dateiname_bereinigt("Green Line / Neu"), "green_line___neu");
    }

    #[test]
    fn email_domain_klein() {
        assert_eq!(email_normalisiert(" Tom@Example.COM "), "Tom@example.com");
        assert_eq!(email_normalisiert("ohne"), "ohne");
    }

    #[test]
    fn kennwortregeln() {
        assert_eq!(kennwort_fehler("", true), vec![KENNWORT_FEHLT]);
        assert!(kennwort_fehler("", false).is_empty());
        assert_eq!(kennwort_fehler("abc", false), vec![KENNWORT_ZU_KURZ]);
        assert!(kennwort_fehler("abcdef", true).is_empty());
    }
}
