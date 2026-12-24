//! Offline-Abgleich der PWA (`sync_pull`, Welle 4, KK-35). Das Hochladen einer Offline-Antwort
//! (`sync_push`) verbucht wie online über [`super::lernen::antwort_verbuchen`].

use chrono::NaiveDate;

use crate::id::{BenutzerId, KarteId, LernblockId};
use crate::leitner::Kartenstand;
use crate::ports::{Bestaende, Ergebnis, Offlineblock, Offlinekarte, Umwelt};

/// Was die PWA für die Offline-Nutzung bekommt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offlineabzug {
    pub bloecke: Vec<Offlineblock>,
    pub karten: Vec<Offlinekarte>,
    /// Die vorhandenen Stände des Kontos zu diesen Karten (neue werden nicht angelegt), nach
    /// Kartennummer.
    pub staende: Vec<Kartenstand>,
    /// Der Tag des Abzugs (`date.today()`).
    pub heute: NaiveDate,
}

/// Der Abzug für die Offline-Nutzung: Ohne Angabe kommen die gewählten Blöcke des Kontos, mit
/// Angabe genau die genannten, auch ungewählte (jeder Angemeldete darf jeden Block ansehen). Der
/// Lernstand ist immer nur der eigene.
pub async fn offline_abzug<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    genannt: &[LernblockId],
) -> Ergebnis<Offlineabzug> {
    let ids = if genannt.is_empty() {
        b.gewaehlte_bloecke(benutzer).await?
    } else {
        genannt.to_vec()
    };
    let bloecke = b.offline_bloecke(&ids).await?;
    let vorhanden: Vec<LernblockId> = bloecke.iter().map(|x| x.id).collect();
    let karten = b.offline_karten(&vorhanden).await?;
    let karten_ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
    let mut staende = b.kartenstaende(benutzer, &karten_ids).await?;
    staende.sort_by_key(|s| s.karte.get());
    Ok(Offlineabzug {
        bloecke,
        karten,
        staende,
        heute: u.heute(),
    })
}

/// `?bloecke=3,7,12` wie `_block_ids_aus_parameter`: Teile ohne Leerraum am Rand, die nur aus
/// Ziffern bestehen, gelten; alles andere wird still übergangen.
pub fn bloecke_aus_parameter(roh: &str) -> Vec<LernblockId> {
    roh.split(',')
        .map(str::trim)
        .filter(|t| !t.is_empty() && t.chars().all(|z| z.is_ascii_digit()))
        .filter_map(|t| t.parse::<i64>().ok())
        .map(LernblockId::from_trusted)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nummern(roh: &str) -> Vec<i64> {
        bloecke_aus_parameter(roh)
            .into_iter()
            .map(LernblockId::get)
            .collect()
    }

    #[test]
    fn parameter_wie_django() {
        assert_eq!(nummern("3,7,12"), vec![3, 7, 12]);
        assert_eq!(nummern(" 3 , 7"), vec![3, 7]);
        assert_eq!(nummern("abc,,x"), Vec::<i64>::new());
        assert_eq!(nummern("-1,+2,4"), vec![4]);
        assert_eq!(nummern(""), Vec::<i64>::new());
    }
}
