//! Port für die Verwaltung des Lernstoffs (Welle 5, Paket 5d, KK-36): Blöcke, Karten, Bücher
//! (Lehrwerke) und Kapitel (Einheiten) anlegen, ändern, löschen. Nur Mitarbeiter erreichen die
//! Anwendungsfälle dazu (`staff_required`).
//!
//! Das Django-Schema kaskadiert nicht in der Datenbank (Entscheidung E4): Wo Django beim Löschen
//! abhängige Zeilen mitnimmt, löscht der Adapter sie in derselben Transaktion.

use std::future::Future;

use crate::id::{
    BenutzerId, EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId,
};
use crate::lernstoff::{Einheit, Lehrwerk};
use crate::ports::{Ergebnis, Zeitpunkt};

/// Die Felder des Blockformulars (`lernblock_form.html`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Blockdaten {
    pub name: String,
    pub beschreibung: String,
    pub lehrbuch: String,
    pub bidirektional: bool,
    pub einheit: Option<EinheitId>,
}

/// Die Felder einer Karte (`karte_form.html`, CSV-Zeile).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kartendaten {
    pub begriff: String,
    pub definition: String,
    pub beispiele: String,
    pub zusatz_label: String,
    pub zusatz_wert: String,
}

/// Die Felder eines Buchs (`buch_form.html`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Buchdaten {
    pub name: String,
    pub band: String,
    pub verlag: String,
    pub schulfach: Option<SchulfachId>,
    pub jahrgangsstufe: Option<JahrgangsstufeId>,
}

/// Die Felder eines Kapitels (`kapitel_form.html`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kapiteldaten {
    pub name: String,
    pub beschreibung: String,
    pub reihenfolge: i64,
}

/// Ein Buch mit dem, was nur die Verwaltung zeigt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buch {
    pub lehrwerk: Lehrwerk,
    pub verlag: String,
}

/// Ein Kapitel mit dem, was nur die Verwaltung zeigt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kapitel {
    pub einheit: Einheit,
    pub beschreibung: String,
}

pub trait Pflege: Send + Sync + 'static {
    /// Alle Bücher, nach Name und Band (`Lehrwerk.Meta.ordering`).
    fn buecher(&self) -> impl Future<Output = Ergebnis<Vec<Buch>>> + Send;
    /// Die Kapitel eines Buchs, nach Reihenfolge und Name.
    fn kapitel_des_buchs(
        &self,
        buch: LehrwerkId,
    ) -> impl Future<Output = Ergebnis<Vec<Kapitel>>> + Send;
    /// Ein Kapitel, `None`, wenn es es nicht gibt.
    fn kapitel(&self, id: EinheitId) -> impl Future<Output = Ergebnis<Option<Kapitel>>> + Send;

    /// Block anlegen und dem Anlegenden zuordnen (`BenutzerLernblock`), in einem Zug.
    fn block_anlegen(
        &self,
        daten: &Blockdaten,
        benutzer: BenutzerId,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<LernblockId>> + Send;
    fn block_aendern(
        &self,
        id: LernblockId,
        daten: &Blockdaten,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Block samt Karten, deren Ständen, Antworten und Testeinträgen, Zuordnungen und
    /// Tagesstatistik löschen.
    fn block_loeschen(&self, id: LernblockId) -> impl Future<Output = Ergebnis<()>> + Send;

    fn karte_anlegen(
        &self,
        block: LernblockId,
        daten: &Kartendaten,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<KarteId>> + Send;
    fn karte_aendern(
        &self,
        id: KarteId,
        daten: &Kartendaten,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Karte samt Ständen, Antworten und Testeinträgen löschen.
    fn karte_loeschen(&self, id: KarteId) -> impl Future<Output = Ergebnis<()>> + Send;

    fn buch_anlegen(
        &self,
        daten: &Buchdaten,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<LehrwerkId>> + Send;
    fn buch_aendern(
        &self,
        id: LehrwerkId,
        daten: &Buchdaten,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Buch samt Kapiteln löschen (Django: `CASCADE`); Verweise von Blöcken und Importprotokoll
    /// werden leer (`SET_NULL`).
    fn buch_loeschen(&self, id: LehrwerkId) -> impl Future<Output = Ergebnis<()>> + Send;

    fn kapitel_anlegen(
        &self,
        buch: LehrwerkId,
        daten: &Kapiteldaten,
    ) -> impl Future<Output = Ergebnis<EinheitId>> + Send;
    fn kapitel_aendern(
        &self,
        id: EinheitId,
        daten: &Kapiteldaten,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Kapitel löschen; Verweise von Blöcken werden leer (`SET_NULL`).
    fn kapitel_loeschen(&self, id: EinheitId) -> impl Future<Output = Ergebnis<()>> + Send;
}
