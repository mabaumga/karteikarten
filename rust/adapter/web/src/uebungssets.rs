//! Paket 5c der Welle 5 (KK-36): Übungssets (Tests): Liste, Anlegen, Bearbeiten, Löschen, Seite, Lernen, Zurücksetzen, Fortschritt, Karten übernehmen und herausnehmen.

use karteikarten_domain::ports::{Bestaende, Umwelt};

use crate::Routen;

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    Vec::new()
}
