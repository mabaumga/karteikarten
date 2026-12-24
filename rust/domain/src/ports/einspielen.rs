//! Port für den JSON-Upload (Paket 5f, KK-18, KK-40): den Bestand eines Buchs zum Abgleich lesen
//! und einen fertig ausgerechneten [`Einspielplan`] in **einem** Aufruf schreiben. Der Adapter führt
//! den Plan in einer Transaktion aus; scheitert ein Schritt (etwa weil eine Karte des Plans nicht
//! mehr da ist), bleibt alles, wie es war.
//!
//! Anders als Djangos `JSONImporter` (löscht die Karten eines vorhandenen Blocks und legt sie neu
//! an, der Lernstand fällt mit) gleicht der Plan die Karten per Begriff ab: vorhandene Karten
//! behalten Nummer, Lernstand und Antworten. Karten, die in der Datei fehlen, entfernt der Adapter
//! nur, wenn der Plan es ausdrücklich sagt ([`Einspielplan::entfernen`]).

use std::future::Future;

use crate::id::{EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId};
use crate::lerninhalt::Karteninhalt;
use crate::ports::{Ergebnis, Offlinekarte, Zeitpunkt};

/// Eine vorhandene Karte mit allen gespeicherten Feldern und dem, was an ihr hängt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bestandskarte {
    pub felder: Offlinekarte,
    /// Zahl der Lernstände (`BenutzerKarteStatus`) aller Konten.
    pub lernstaende: usize,
    /// Zahl der Antworten (`Lernergebnis`) aller Konten.
    pub antworten: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bestandsblock {
    pub id: LernblockId,
    pub name: String,
    /// Die Karten nach Begriff.
    pub karten: Vec<Bestandskarte>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bestandskapitel {
    pub id: EinheitId,
    pub name: String,
    /// Die Blöcke des Kapitels nach Name und Nummer.
    pub bloecke: Vec<Bestandsblock>,
}

/// Ein vorhandenes Buch mit Kapiteln (nach Nummer), Blöcken und Karten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bestandsbuch {
    pub id: LehrwerkId,
    pub verlag: String,
    /// `sprachen` als gespeicherter JSON-Text.
    pub sprachen: String,
    pub jahrgangsstufe: Option<JahrgangsstufeId>,
    pub kapitel: Vec<Bestandskapitel>,
}

/// Verweis auf etwas Vorhandenes oder das, was neu anzulegen ist.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Bezug<I, N> {
    Vorhanden(I),
    Neu(N),
}

/// Das Buch, wie es nach dem Einspielen aussieht (`get_or_create_lehrwerk`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planbuch {
    /// `None`: neu anlegen.
    pub id: Option<LehrwerkId>,
    pub name: String,
    pub band: String,
    pub verlag: String,
    /// `sprachen` als JSON-Text.
    pub sprachen: String,
    /// Schulfach per Name (`get_or_create`).
    pub schulfach: Bezug<SchulfachId, String>,
    /// Jahrgangsstufe per Stufe; `None`: keine.
    pub jahrgangsstufe: Option<Bezug<JahrgangsstufeId, i64>>,
}

/// Eine Karte, die in der Datei fehlt, mit dem, was an ihr hängt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fehlkarte {
    pub id: KarteId,
    pub begriff: String,
    pub lernstaende: usize,
    pub antworten: usize,
}

/// Ein Block mit den Schritten für seine Karten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planblock {
    /// `None`: neu anlegen.
    pub id: Option<LernblockId>,
    pub name: String,
    pub beschreibung: String,
    pub bidirektional: bool,
    /// `feld_konfiguration` als JSON-Text.
    pub feld_konfiguration: String,
    pub neu: Vec<Karteninhalt>,
    pub aendern: Vec<(KarteId, Karteninhalt)>,
    pub unveraendert: Vec<KarteId>,
    pub fehlend: Vec<Fehlkarte>,
}

/// Ein Kapitel mit seinen Blöcken in der Reihenfolge der Datei.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plankapitel {
    /// `None`: neu anlegen.
    pub id: Option<EinheitId>,
    pub name: String,
    pub beschreibung: String,
    pub reihenfolge: i64,
    pub bloecke: Vec<Planblock>,
}

/// Der Eintrag im Importprotokoll (`ImportLog`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Protokoll {
    pub dateiname: String,
    pub datei_hash: String,
    pub nachricht: String,
    pub anzahl_karten: usize,
    pub anzahl_bloecke: usize,
}

/// Alles, was ein Upload schreibt, fertig ausgerechnet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Einspielplan {
    pub buch: Planbuch,
    pub kapitel: Vec<Plankapitel>,
    /// Die Karten unter [`Planblock::fehlend`] entfernen (samt Lernstand, Antworten und
    /// Testeinträgen). Nur nach ausdrücklicher Bestätigung `true`.
    pub entfernen: bool,
    pub protokoll: Protokoll,
}

pub trait Einspielen: Send + Sync + 'static {
    /// Das Buch mit diesem Namen und Band (`get_or_create(name=…, band=…)`), `None`, wenn es es
    /// nicht gibt. Gibt es mehrere, das mit der kleinsten Nummer.
    fn einspielbestand(
        &self,
        name: &str,
        band: &str,
    ) -> impl Future<Output = Ergebnis<Option<Bestandsbuch>>> + Send;

    /// Den Plan in einem Zug ausführen und protokollieren. Ein Verweis auf etwas, das es nicht
    /// (mehr) gibt, ist ein Fehler und ändert nichts.
    fn einspielen(
        &self,
        plan: &Einspielplan,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<LehrwerkId>> + Send;
}
