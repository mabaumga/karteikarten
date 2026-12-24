//! Der Lernstoff: Schulfach, Jahrgangsstufe, Lehrwerk mit Einheiten, Lernblock und Karte.
//!
//! Begriffe wie in `docs/FACHLICHE_BESCHREIBUNG.md`: In der Oberfläche heißt ein Lehrwerk „Buch“,
//! eine Einheit „Kapitel“ und das Leitner-Fach „Stufe“; „Fach“ ist dort das Schulfach.

use crate::id::{EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId};

/// Ein Schulfach (Englisch, Französisch).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Schulfach {
    pub id: SchulfachId,
    pub name: String,
}

/// Eine Jahrgangsstufe, etwa „7. Klasse“.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Jahrgangsstufe {
    pub id: JahrgangsstufeId,
    pub stufe: i64,
    pub bezeichnung: String,
}

impl Jahrgangsstufe {
    /// Anzeige wie `Jahrgangsstufe.__str__`: „7. Klasse“ oder „7. Klasse (Unterstufe)“.
    pub fn anzeige(&self) -> String {
        if self.bezeichnung.is_empty() {
            format!("{}. Klasse", self.stufe)
        } else {
            format!("{}. Klasse ({})", self.stufe, self.bezeichnung)
        }
    }
}

/// Ein Lehrwerk („Buch“), eindeutig über Name und Band.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lehrwerk {
    pub id: LehrwerkId,
    pub name: String,
    pub band: String,
    pub schulfach: Option<SchulfachId>,
    pub jahrgangsstufe: Option<JahrgangsstufeId>,
}

impl Lehrwerk {
    /// Anzeige wie `Lehrwerk.__str__`: „Green Line Band 2“ oder nur der Name.
    pub fn anzeige(&self) -> String {
        if self.band.is_empty() {
            self.name.clone()
        } else {
            format!("{} Band {}", self.name, self.band)
        }
    }
}

/// Eine Einheit eines Lehrwerks („Kapitel“), eindeutig über Lehrwerk und Name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Einheit {
    pub id: EinheitId,
    pub lehrwerk: LehrwerkId,
    pub name: String,
    pub reihenfolge: i64,
}

/// Ein Lernblock: eine Kartenmenge zu einem Thema.
///
/// `schulfach` und `jahrgangsstufe` sind die alten direkten Felder; angezeigt wird das Schulfach
/// über die Einheit, wenn deren Lehrwerk eines hat (siehe [`Einordnung`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lernblock {
    pub id: LernblockId,
    pub name: String,
    pub schulfach: Option<SchulfachId>,
    pub jahrgangsstufe: Option<JahrgangsstufeId>,
    pub einheit: Option<EinheitId>,
    /// Auch rückwärts lernen (Definition → Begriff).
    pub bidirektional: bool,
    /// Feldbezeichnung der Vorderseite aus `feld_konfiguration`, sonst „Begriff“.
    pub vorderseite: Option<String>,
    /// Feldbezeichnung der Rückseite aus `feld_konfiguration`, sonst „Definition“.
    pub rueckseite: Option<String>,
    /// Freie Beschreibung (`beschreibung`), oft leer.
    pub beschreibung: String,
    /// Das alte Textfeld Lehrbuch (`lehrbuch`), angezeigt, wenn keine Einheit gesetzt ist.
    pub lehrbuch: String,
}

impl Lernblock {
    pub fn vorderseite_label(&self) -> &str {
        self.vorderseite.as_deref().unwrap_or("Begriff")
    }

    pub fn rueckseite_label(&self) -> &str {
        self.rueckseite.as_deref().unwrap_or("Definition")
    }
}

/// Eine Karteikarte, eindeutig über Lernblock und Begriff.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Karte {
    pub id: KarteId,
    pub lernblock: LernblockId,
    pub begriff: String,
    pub definition: String,
    /// Anwendungsbeispiele (`beispiele`), oft leer.
    pub beispiele: String,
    /// Bezeichnung und Inhalt des Zusatzfeldes (`zusatz_label`, `zusatz_wert`), oft leer.
    pub zusatz_label: String,
    pub zusatz_wert: String,
}

/// Wo ein Lernblock steht: Einheit, Lehrwerk und das angezeigte Schulfach.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Einordnung {
    pub einheit: Option<Einheit>,
    pub lehrwerk: Option<Lehrwerk>,
    /// Das angezeigte Schulfach (`display_schulfach`): das des Lehrwerks, sonst das direkte Feld.
    pub schulfach: Option<Schulfach>,
}

/// Ein Lernblock mit seiner Einordnung, so wie Listen und Auswertungen ihn brauchen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EingeordneterBlock {
    pub block: Lernblock,
    pub einordnung: Einordnung,
}

/// Das angezeigte Schulfach eines Blocks (`Lernblock.display_schulfach`): Hat das Lehrwerk der
/// Einheit ein Schulfach, gilt es, sonst das direkte Feld des Blocks.
pub fn angezeigtes_schulfach(
    block: &Lernblock,
    lehrwerk: Option<&Lehrwerk>,
) -> Option<SchulfachId> {
    lehrwerk.and_then(|l| l.schulfach).or(block.schulfach)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> Lernblock {
        Lernblock {
            id: LernblockId::from_trusted(1),
            name: "Unit 1".into(),
            schulfach: Some(SchulfachId::from_trusted(1)),
            jahrgangsstufe: None,
            einheit: None,
            bidirektional: false,
            vorderseite: None,
            rueckseite: Some("Englisch".into()),
            beschreibung: String::new(),
            lehrbuch: String::new(),
        }
    }

    #[test]
    fn feldbezeichnungen_fallen_auf_begriff_und_definition_zurueck() {
        let b = block();
        assert_eq!(b.vorderseite_label(), "Begriff");
        assert_eq!(b.rueckseite_label(), "Englisch");
    }

    #[test]
    fn schulfach_des_lehrwerks_geht_vor() {
        let b = block();
        let mut lw = Lehrwerk {
            id: LehrwerkId::from_trusted(1),
            name: "Green Line".into(),
            band: "2".into(),
            schulfach: Some(SchulfachId::from_trusted(7)),
            jahrgangsstufe: None,
        };
        assert_eq!(
            angezeigtes_schulfach(&b, Some(&lw)),
            Some(SchulfachId::from_trusted(7))
        );
        lw.schulfach = None;
        assert_eq!(
            angezeigtes_schulfach(&b, Some(&lw)),
            Some(SchulfachId::from_trusted(1))
        );
        assert_eq!(lw.anzeige(), "Green Line Band 2");
    }

    #[test]
    fn jahrgangsstufe_anzeige() {
        let mut j = Jahrgangsstufe {
            id: JahrgangsstufeId::from_trusted(1),
            stufe: 7,
            bezeichnung: String::new(),
        };
        assert_eq!(j.anzeige(), "7. Klasse");
        j.bezeichnung = "Unterstufe".into();
        assert_eq!(j.anzeige(), "7. Klasse (Unterstufe)");
    }
}
