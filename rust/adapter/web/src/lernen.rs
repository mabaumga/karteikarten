//! Paket 5b der Welle 5 (KK-36): Lernen und Kombiniert: Blockseite, Kartenauswahl, Moduswahl, Abfragen (klassisch, rückwärts, Multiple Choice, Tippen), kombiniertes Lernen, Zurücksetzen, Tipp-Antwort, Offline-Seite.

use karteikarten_domain::ports::{Bestaende, Umwelt};

use crate::Routen;

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    Vec::new()
}
