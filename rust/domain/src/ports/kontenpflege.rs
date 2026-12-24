//! Ports für Benutzerverwaltung und Sicherung (Welle 5, Paket 5e, KK-36): Konten anlegen, ändern,
//! löschen und den Lernstoff für die Sicherung lesen. Nur Mitarbeiter erreichen die
//! Anwendungsfälle dazu (`staff_required`).
//!
//! Das Django-Schema kaskadiert nicht in der Datenbank (Entscheidung E4): Löschen eines Kontos
//! nimmt alles mit, was Django per `on_delete=CASCADE` mitnimmt, ausdrücklich und in derselben
//! Transaktion, dazu die Sitzungen der Rust-Fassung (`rs_sitzung`).

use std::future::Future;

use crate::id::BenutzerId;
use crate::ports::{Benutzer, Ergebnis, Offlinekarte, Zeitpunkt};

/// Ein Konto, wie die Benutzerverwaltung es zeigt (`User` samt `BenutzerStatistik`). Fehlt die
/// Statistik, gelten ihre Vorgaben.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Konto {
    pub benutzer: Benutzer,
    pub email: String,
    /// `is_active`.
    pub aktiv: bool,
    pub muss_passwort_aendern: bool,
    /// Anzahl der gewählten Lernblöcke (`BenutzerLernblock`).
    pub bloecke: usize,
    pub streak: i64,
    pub gesamt_gelernt: i64,
    pub gesamt_richtig: i64,
}

/// Ein neues Konto (`create_user`): das Kennwort kommt schon gehasht, die Pflicht zum
/// Kennwortwechsel setzt der Adapter in derselben Transaktion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kontodaten {
    pub benutzername: String,
    pub vorname: String,
    pub nachname: String,
    pub email: String,
    pub mitarbeiter: bool,
    pub kennwort_hash: String,
}

/// Was die Bearbeitung eines Kontos ändert. Mit neuem Kennwort (schon gehasht) gilt die Pflicht
/// zum Wechsel, und alle Sitzungen des Kontos enden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kontoaenderung {
    pub vorname: String,
    pub nachname: String,
    pub email: String,
    pub mitarbeiter: bool,
    pub aktiv: bool,
    pub kennwort_hash: Option<String>,
}

/// Ergebnis des Anlegens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kontoanlage {
    Angelegt(BenutzerId),
    /// Der Benutzername ist vergeben (`username` ist eindeutig).
    NameVergeben,
}

pub trait Kontenpflege: Send + Sync + 'static {
    /// Alle Konten, nach Benutzername sortiert.
    fn konten(&self) -> impl Future<Output = Ergebnis<Vec<Konto>>> + Send;
    /// Ein Konto, `None`, wenn es es nicht gibt.
    fn konto_mit_statistik(
        &self,
        id: BenutzerId,
    ) -> impl Future<Output = Ergebnis<Option<Konto>>> + Send;
    /// Gibt es den Benutzernamen schon (genau, wie Djangos `filter(username=…)`)?
    fn benutzername_vergeben(&self, name: &str) -> impl Future<Output = Ergebnis<bool>> + Send;
    /// Konto samt Statistik (Pflicht zum Kennwortwechsel) in einem Zug anlegen.
    fn konto_anlegen(
        &self,
        daten: &Kontodaten,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<Kontoanlage>> + Send;
    /// Ändern; `false`, wenn es das Konto nicht gibt.
    fn konto_aendern(
        &self,
        id: BenutzerId,
        aenderung: &Kontoaenderung,
    ) -> impl Future<Output = Ergebnis<bool>> + Send;
    /// Löschen samt allem, was am Konto hängt; `false`, wenn es das Konto nicht gibt.
    fn konto_loeschen(&self, id: BenutzerId) -> impl Future<Output = Ergebnis<bool>> + Send;
}

/// Ein Kapitel mit seinen Blöcken, für die Sicherung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exportkapitel {
    pub name: String,
    pub beschreibung: String,
    pub bloecke: Vec<Exportblock>,
}

/// Ein Block mit allen Karten (nach Begriff sortiert), für die Sicherung.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exportblock {
    pub name: String,
    pub beschreibung: String,
    pub bidirektional: bool,
    /// `feld_konfiguration` als gespeicherter JSON-Text.
    pub feld_konfiguration: String,
    pub karten: Vec<Offlinekarte>,
}

/// Ein Buch mit Kapiteln, Blöcken und Karten, für die Sicherung (`JSONExporter`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exportbuch {
    pub name: String,
    pub band: String,
    pub verlag: String,
    /// `sprachen` als gespeicherter JSON-Text.
    pub sprachen: String,
    pub schulfach: Option<String>,
    pub jahrgangsstufe: Option<i64>,
    pub kapitel: Vec<Exportkapitel>,
}

impl Exportbuch {
    pub fn anzahl_karten(&self) -> usize {
        self.kapitel
            .iter()
            .flat_map(|k| &k.bloecke)
            .map(|b| b.karten.len())
            .sum()
    }
}

/// Der Lernstoff als Ganzes, lesend, für die Sicherung.
pub trait Sicherung: Send + Sync + 'static {
    /// Alle Bücher nach Name und Band; Kapitel nach Reihenfolge und Name, Blöcke nach Name,
    /// Karten nach Begriff. Karten ohne Block-Kapitel-Zuordnung gehören zu keinem Buch.
    fn sicherungsinhalt(&self) -> impl Future<Output = Ergebnis<Vec<Exportbuch>>> + Send;
}
