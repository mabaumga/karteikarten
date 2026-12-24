//! Die vier Lernmodi (`LERNMODI` in `views.py`) und wann ein Modus angeboten wird.

/// Ein Lernmodus. Reihenfolge wie in der Oberfläche; der erste ist der Rückfall.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Lernmodus {
    Klassisch,
    Tippen,
    Rueckwaerts,
    MultipleChoice,
}

impl Lernmodus {
    pub const ALLE: [Lernmodus; 4] = [
        Lernmodus::Klassisch,
        Lernmodus::Tippen,
        Lernmodus::Rueckwaerts,
        Lernmodus::MultipleChoice,
    ];

    /// Der gespeicherte Schlüssel (`bevorzugter_modus`, `Lernergebnis.modus`).
    pub fn schluessel(self) -> &'static str {
        match self {
            Lernmodus::Klassisch => "klassisch",
            Lernmodus::Tippen => "tippen",
            Lernmodus::Rueckwaerts => "rueckwaerts",
            Lernmodus::MultipleChoice => "multiple_choice",
        }
    }

    /// Ein bekannter Schlüssel; unbekannte ergeben `None` (die Wahl wird dann ignoriert).
    pub fn aus_schluessel(text: &str) -> Option<Self> {
        Self::ALLE.into_iter().find(|m| m.schluessel() == text)
    }

    /// Ein gespeicherter Wert beim Lesen: Unbekanntes fällt auf „klassisch“ zurück, wie
    /// `MODI_NACH_SCHLUESSEL.get(…, LERNMODI[0])`.
    pub fn gespeichert(text: &str) -> Self {
        Self::aus_schluessel(text).unwrap_or(Lernmodus::Klassisch)
    }

    pub fn name(self) -> &'static str {
        match self {
            Lernmodus::Klassisch => "Klassisch",
            Lernmodus::Tippen => "Eintippen",
            Lernmodus::Rueckwaerts => "Rueckwaerts",
            Lernmodus::MultipleChoice => "Multiple Choice",
        }
    }

    /// Braucht der Modus einen beidseitigen Block?
    pub fn braucht_beide_richtungen(self) -> bool {
        matches!(self, Lernmodus::Rueckwaerts)
    }

    /// Mindestzahl Karten in der Kartenmenge.
    pub fn mindestkarten(self) -> usize {
        match self {
            Lernmodus::MultipleChoice => 4,
            Lernmodus::Klassisch | Lernmodus::Tippen | Lernmodus::Rueckwaerts => 0,
        }
    }

    /// Gibt es den Modus über mehrere Blöcke? Rückwärts nicht (`kombiniert_url: None`).
    pub fn kombiniert_moeglich(self) -> bool {
        !matches!(self, Lernmodus::Rueckwaerts)
    }

    /// Passt der Modus zu einer Kartenmenge (`_modus_moeglich`)?
    pub fn moeglich(self, bidirektional: bool, anzahl_karten: usize) -> bool {
        if self.braucht_beide_richtungen() && !bidirektional {
            return false;
        }
        anzahl_karten >= self.mindestkarten()
    }

    /// Der bevorzugte Modus, sonst der nächstbeste, der passt (`_bevorzugter_modus`): Passt er
    /// nicht, gilt „klassisch“.
    pub fn oder_klassisch(self, bidirektional: bool, anzahl_karten: usize) -> Self {
        if self.moeglich(bidirektional, anzahl_karten) {
            self
        } else {
            Lernmodus::Klassisch
        }
    }

    /// Der Modus über mehrere Blöcke (`lernen_alles`): Rückwärts gibt es dort nicht.
    pub fn kombiniert(self) -> Self {
        if self.kombiniert_moeglich() {
            self
        } else {
            Lernmodus::Klassisch
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unbekannter_schluessel_faellt_auf_klassisch() {
        assert_eq!(Lernmodus::aus_schluessel("zauber"), None);
        assert_eq!(Lernmodus::gespeichert("zauber"), Lernmodus::Klassisch);
        assert_eq!(
            Lernmodus::gespeichert("multiple_choice"),
            Lernmodus::MultipleChoice
        );
    }

    #[test]
    fn rueckwaerts_und_multiple_choice_haben_bedingungen() {
        assert_eq!(
            Lernmodus::Rueckwaerts.oder_klassisch(false, 10),
            Lernmodus::Klassisch
        );
        assert_eq!(
            Lernmodus::Rueckwaerts.oder_klassisch(true, 1),
            Lernmodus::Rueckwaerts
        );
        assert_eq!(
            Lernmodus::MultipleChoice.oder_klassisch(true, 3),
            Lernmodus::Klassisch
        );
        assert_eq!(
            Lernmodus::MultipleChoice.oder_klassisch(false, 4),
            Lernmodus::MultipleChoice
        );
        assert_eq!(Lernmodus::Rueckwaerts.kombiniert(), Lernmodus::Klassisch);
    }
}
