//! Anmeldung, Sitzungen und Kennwortwechsel (ADR 0002), soweit Fachlichkeit: welche Regeln ein
//! neues Kennwort erfüllen muss (`passwort_aendern` in `views.py`), wer welche Bereiche betreten
//! darf (Rollen). Kennwortprüfung und Hash rechnet der Web-Adapter mit `chassis-zugang`; die
//! Domain kennt nur, ob das aktuelle Kennwort stimmte.

use crate::id::BenutzerId;
use crate::ports::{Anmeldekonto, Ergebnis, Sitzungskonto, Umwelt, Zeitpunkt, Zugang};

/// Die Fehlertexte der Django-Fassung, wörtlich (Umlaute dort als `ae`/`oe`/`ue`).
pub const AKTUELL_FALSCH: &str = "Aktuelles Passwort ist falsch.";
pub const NEU_FEHLT: &str = "Neues Passwort ist erforderlich.";
pub const NEU_ZU_KURZ: &str = "Neues Passwort muss mindestens 6 Zeichen haben.";
pub const UNGLEICH: &str = "Passwoerter stimmen nicht ueberein.";
pub const UNVERAENDERT: &str = "Neues Passwort muss sich vom aktuellen unterscheiden.";

/// Mindestlänge des neuen Kennworts in Zeichen (Python `len`, also Unicode-Codepunkte).
pub const MINDESTLAENGE: usize = 6;

/// Die Fehler eines Kennwortwechsels in der Reihenfolge der Django-Fassung; leer heißt gültig.
/// `aktuell_stimmt` ist das Ergebnis der Prüfung des aktuellen Kennworts gegen den Hash.
pub fn kennwortwechsel_pruefen(
    aktuell_stimmt: bool,
    aktuell: &str,
    neu: &str,
    bestaetigung: &str,
) -> Vec<&'static str> {
    let mut fehler = Vec::new();
    if !aktuell_stimmt {
        fehler.push(AKTUELL_FALSCH);
    }
    if neu.is_empty() {
        fehler.push(NEU_FEHLT);
    } else if neu.chars().count() < MINDESTLAENGE {
        fehler.push(NEU_ZU_KURZ);
    }
    if neu != bestaetigung {
        fehler.push(UNGLEICH);
    }
    if aktuell == neu {
        fehler.push(UNVERAENDERT);
    }
    fehler
}

/// Das Konto zum Benutzernamen, nur wenn es aktiv ist; ein gesperrtes zählt wie ein unbekanntes.
pub async fn anmeldekonto<Z: Zugang>(z: &Z, benutzername: &str) -> Ergebnis<Option<Anmeldekonto>> {
    Ok(z.anmeldekonto(benutzername).await?.filter(|k| k.aktiv))
}

pub async fn sitzung_eroeffnen<Z: Zugang, U: Umwelt>(
    z: &Z,
    u: &U,
    benutzer: BenutzerId,
    token_hash: &str,
    ablauf: Zeitpunkt,
) -> Ergebnis<()> {
    z.sitzung_eroeffnen(benutzer, token_hash, ablauf, u.jetzt())
        .await
}

pub async fn angemeldet<Z: Zugang, U: Umwelt>(
    z: &Z,
    u: &U,
    token_hash: &str,
) -> Ergebnis<Option<Sitzungskonto>> {
    z.sitzungskonto(token_hash, u.jetzt()).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alle_fehler_in_der_reihenfolge_von_django() {
        assert_eq!(
            kennwortwechsel_pruefen(false, "abc", "", "x"),
            vec![AKTUELL_FALSCH, NEU_FEHLT, UNGLEICH]
        );
        assert_eq!(
            kennwortwechsel_pruefen(true, "alt-kennwort", "kurz", "kurz"),
            vec![NEU_ZU_KURZ]
        );
        assert_eq!(
            kennwortwechsel_pruefen(true, "gleich-1", "gleich-1", "gleich-1"),
            vec![UNVERAENDERT]
        );
        assert!(kennwortwechsel_pruefen(true, "alt-kennwort", "neues-1", "neues-1").is_empty());
    }

    #[test]
    fn die_laenge_zaehlt_zeichen_nicht_bytes() {
        assert!(kennwortwechsel_pruefen(true, "x", "äöüßéè", "äöüßéè").is_empty());
        assert_eq!(
            kennwortwechsel_pruefen(true, "x", "äöüßé", "äöüßé"),
            vec![NEU_ZU_KURZ]
        );
    }
}
