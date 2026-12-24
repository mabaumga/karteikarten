//! Paket 5d der Welle 5 (KK-36): Verwaltung: Blöcke, Karten, CSV-Import, Bücher, Kapitel, JSON-Upload (KK-18, KK-40).

use karteikarten_domain::ports::{Bestaende, Umwelt};

use crate::Routen;

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    Vec::new()
}
