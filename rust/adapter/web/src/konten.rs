//! Paket 5e der Welle 5 (KK-36): Benutzerverwaltung und Sicherung.

use karteikarten_domain::ports::{Bestaende, Umwelt};

use crate::Routen;

pub fn routen<B: Bestaende, U: Umwelt>() -> Routen<B, U> {
    Vec::new()
}
