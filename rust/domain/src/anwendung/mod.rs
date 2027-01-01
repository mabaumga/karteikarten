//! Anwendungsfälle je Bereich. Der Web-Adapter erreicht sie nur über die Fassade
//! [`Anwendung`](fassade::Anwendung); die Funktionen hier nehmen Bestand und Umwelt als Parameter.
//!
//! `Ok(None)` heißt durchweg „gibt es nicht oder ist fremd“ (404), nie ein Fehler.

pub mod abgleich;
pub mod auswertung;
pub mod blockauswahl;
pub mod einspielen;
pub mod fassade;
pub mod kontenpflege;
pub mod lernen;
pub mod uebungssets;
pub mod verwaltung;
pub mod zugang;

use crate::id::{BenutzerId, KarteId};
use crate::leitner::Kartenstand;
use crate::lernstoff::Karte;
use crate::ports::{Bestaende, Ergebnis, Umwelt};

/// Die Stände zu Karten, fehlende angelegt, als Paare in der Reihenfolge der Karten.
async fn mit_staenden<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    karten: Vec<Karte>,
) -> Ergebnis<Vec<(Karte, Kartenstand)>> {
    let ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
    let staende = b.kartenstaende_sichern(benutzer, &ids, u.heute()).await?;
    Ok(karten.into_iter().zip(staende).collect())
}
