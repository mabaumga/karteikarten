//! Port für den Offline-Abgleich der PWA (`api/sync/pull`, Welle 4, KK-35): Blöcke und Karten mit
//! allen Feldern, die die Karte offline zeigt. Die übrigen Ports kennen nur, was die Abfrage online
//! braucht; die Offline-Fassung braucht mehr (Beispiele, Zusatzfelder, Seite).

use std::future::Future;

use crate::id::{KarteId, LernblockId};
use crate::ports::Ergebnis;

/// Ein Block, wie ihn die PWA ablegt (`values("id", "name", "beschreibung", "thema",
/// "bidirektional")`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offlineblock {
    pub id: LernblockId,
    pub name: String,
    pub beschreibung: String,
    pub thema: String,
    pub bidirektional: bool,
}

/// Eine Karte mit allen Feldern der Offline-Nutzung. Die drei JSON-Felder (`JSONField`) bleiben
/// der gespeicherte JSON-Text; der Web-Adapter gibt sie als JSON weiter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offlinekarte {
    pub id: KarteId,
    pub lernblock: LernblockId,
    pub begriff: String,
    pub definition: String,
    pub beispiele: String,
    pub beispiel_json: String,
    pub zusatz_label: String,
    pub zusatz_wert: String,
    pub zusatz_json: String,
    pub tags: String,
    pub seite: String,
}

/// Lesender Zugriff für den Offline-Abgleich.
pub trait Offline: Send + Sync + 'static {
    /// Die vorhandenen unter den genannten Blöcken, nach Name sortiert.
    fn offline_bloecke(
        &self,
        ids: &[LernblockId],
    ) -> impl Future<Output = Ergebnis<Vec<Offlineblock>>> + Send;
    /// Alle Karten der genannten Blöcke, nach Begriff sortiert.
    fn offline_karten(
        &self,
        bloecke: &[LernblockId],
    ) -> impl Future<Output = Ergebnis<Vec<Offlinekarte>>> + Send;
}
