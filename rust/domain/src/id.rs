//! Typisierte Nummern: Eine Karten-Nummer ist keine Block-Nummer, auch wenn beide in der
//! Datenbank `integer` sind. Der Compiler lehnt jede Vertauschung ab.
//!
//! Die Typen leiten weder `sqlx::Type` noch `serde` ab: Die Domain kennt keine Technik. Wer eine
//! Nummer aus der Außenwelt aufnimmt, ruft [`from_trusted`](KarteId::from_trusted) auf: der
//! Datenbank-Adapter (Zeilen), der Speicher-Adapter (vergibt selbst Nummern) und die Web-Grenze
//! (Nummer aus der Adresse). Text aus einem Formular liest `aus_text`, das wie Djangos
//! `str.isdigit()` nur Ziffern annimmt.

macro_rules! id_typ {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub struct $name(i64);

        impl $name {
            /// Übernimmt eine Nummer aus der Außenwelt, ohne sie zu prüfen.
            pub const fn from_trusted(wert: i64) -> Self {
                Self(wert)
            }

            /// Liest eine Nummer aus einem Formularfeld; `None`, wenn der Text nicht nur aus
            /// Ziffern besteht (wie `str.isdigit()` in Django: kein Vorzeichen, keine Leerzeichen).
            pub fn aus_text(text: &str) -> Option<Self> {
                if text.is_empty() || !text.chars().all(|z| z.is_ascii_digit()) {
                    return None;
                }
                text.parse().ok().map(Self)
            }

            /// Die Nummer, wie Datenbank und Adressen sie führen.
            pub const fn get(self) -> i64 {
                self.0
            }
        }

        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    };
}

id_typ! {
    /// Ein Schulfach (Englisch, Französisch), Tabelle `karteikarten_schulfach`.
    SchulfachId
}

id_typ! {
    /// Eine Jahrgangsstufe (5 bis 13), Tabelle `karteikarten_jahrgangsstufe`.
    JahrgangsstufeId
}

id_typ! {
    /// Ein Lehrwerk („Buch“ in der Oberfläche), Tabelle `karteikarten_lehrwerk`.
    LehrwerkId
}

id_typ! {
    /// Eine Einheit eines Lehrwerks („Kapitel“ in der Oberfläche), Tabelle
    /// `karteikarten_lehrwerkunit`.
    EinheitId
}

id_typ! {
    /// Ein Lernblock, Tabelle `karteikarten_lernblock`.
    LernblockId
}

id_typ! {
    /// Eine Karteikarte, Tabelle `karteikarten_karteikarte`.
    KarteId
}

id_typ! {
    /// Ein Übungsset („Test“), Tabelle `karteikarten_test`.
    TestId
}

id_typ! {
    /// Ein Login-Konto, Tabelle `auth_user`.
    BenutzerId
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aus_text_nimmt_nur_ziffern() {
        assert_eq!(KarteId::aus_text("42"), Some(KarteId::from_trusted(42)));
        assert_eq!(KarteId::aus_text(""), None);
        assert_eq!(KarteId::aus_text("-1"), None);
        assert_eq!(KarteId::aus_text(" 4"), None);
        assert_eq!(KarteId::aus_text("4a"), None);
        assert_eq!(KarteId::aus_text("99999999999999999999"), None);
    }
}
