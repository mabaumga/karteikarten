//! Ports: was die Domain von der Außenwelt braucht. Adapter setzen sie um (Speicher, ab Welle 2
//! SQLite auf dem Django-Schema).
//!
//! Die Futures sind ausdrücklich `Send`, damit ein Server die Anwendungsfälle auf mehreren
//! Threads laufen lassen kann. Was atomar sein muss, ist **eine** Port-Methode (ADR 0007 von
//! SwimManager): der Adapter führt sie in einer Transaktion bzw. unter einer Sperre aus.
//!
//! Reihenfolgen folgen den `Meta.ordering` der Django-Modelle; Texte vergleicht SQLite ohne
//! Collation byteweise, also wie `String::cmp`.

use std::fmt;
use std::future::Future;

use chrono::{NaiveDate, NaiveDateTime};

use crate::id::{
    BenutzerId, EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, TestId,
};
use crate::leitner::Kartenstand;
use crate::lernmodus::Lernmodus;
use crate::lernstoff::{EingeordneterBlock, Einheit, Jahrgangsstufe, Karte, Lehrwerk, Schulfach};

mod einspielen;
mod kontenpflege;
mod offline;
mod pflege;
pub use einspielen::{
    Bestandsblock, Bestandsbuch, Bestandskapitel, Bestandskarte, Bezug, Einspielen, Einspielplan,
    Fehlkarte, Planblock, Planbuch, Plankapitel, Protokoll,
};
pub use kontenpflege::{
    Exportblock, Exportbuch, Exportkapitel, Kontenpflege, Konto, Kontoaenderung, Kontoanlage,
    Kontodaten, Sicherung,
};
pub use offline::{Offline, Offlineblock, Offlinekarte};
pub use pflege::{Blockdaten, Buch, Buchdaten, Kapitel, Kapiteldaten, Kartendaten, Pflege};

/// Ein Fehler der Außenwelt (Datenbank nicht erreichbar o. ä.). Fachliche Ablehnungen sind
/// keine Fehler, sondern Ergebnisse der Anwendungsfälle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fehler(pub String);

impl fmt::Display for Fehler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Fehler {}

pub type Ergebnis<T> = Result<T, Fehler>;

/// Ein Zeitpunkt in UTC (Django speichert `DateTimeField` mit `USE_TZ` als UTC).
pub type Zeitpunkt = NaiveDateTime;

/// Ein Login-Konto (`auth_user`), soweit die Fachlichkeit es braucht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Benutzer {
    pub id: BenutzerId,
    pub benutzername: String,
    pub vorname: String,
    pub nachname: String,
    pub ist_mitarbeiter: bool,
}

/// Eine einzelne Antwort (`Lernergebnis`). `modus` ist der ungeprüft gespeicherte Text der
/// Anfrage (Szenario „Der Modus der Antwort wird ungeprüft gespeichert“).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lernergebnis {
    pub karte: KarteId,
    pub modus: String,
    pub richtig: bool,
    pub zeitstempel: Zeitpunkt,
}

/// Tagessumme je Konto, Block und Tag (`TagesStatistik`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tagesstatistik {
    pub lernblock: LernblockId,
    pub datum: NaiveDate,
    pub gelernt: i64,
    pub richtig: i64,
    pub falsch: i64,
}

/// Profil und Gesamtzahlen eines Kontos (`BenutzerStatistik`). Fehlt die Zeile, gilt
/// [`Default`] (so legt `get_or_create_for_user` sie an: Modus „klassisch“, alles andere leer).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Benutzerstatistik {
    pub bevorzugte_jahrgangsstufe: Option<JahrgangsstufeId>,
    /// Der gespeicherte Text; gelesen über [`Lernmodus::gespeichert`].
    pub bevorzugter_modus: String,
    pub muss_passwort_aendern: bool,
    pub letzter_lerntag: Option<NaiveDate>,
    pub streak: i64,
    pub gesamt_gelernt: i64,
    pub gesamt_richtig: i64,
}

impl Default for Benutzerstatistik {
    fn default() -> Self {
        Self {
            bevorzugte_jahrgangsstufe: None,
            bevorzugter_modus: Lernmodus::Klassisch.schluessel().to_string(),
            muss_passwort_aendern: false,
            letzter_lerntag: None,
            streak: 0,
            gesamt_gelernt: 0,
            gesamt_richtig: 0,
        }
    }
}

impl Benutzerstatistik {
    pub fn modus(&self) -> Lernmodus {
        Lernmodus::gespeichert(&self.bevorzugter_modus)
    }
}

/// Alles, was eine Antwort schreibt, als **ein** Aufruf: Kartenstand, Lernergebnis,
/// Tagesstatistik (+1) und Gesamtzahlen (+1). Die Serie steht nur bei richtiger Antwort an.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Antwortbuchung {
    pub benutzer: BenutzerId,
    pub lernblock: LernblockId,
    pub stand: Kartenstand,
    pub ergebnis: Lernergebnis,
    pub heute: NaiveDate,
    /// Neue Serie und letzter Lerntag, nur bei richtiger Antwort (`update_streak`).
    pub serie: Option<(i64, NaiveDate)>,
}

/// Ein Übungssets („Test“): eine Kartenmenge eines Kontos über Blockgrenzen hinweg. Die Karten
/// werden verwiesen, nicht kopiert.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Test {
    pub id: TestId,
    pub benutzer: BenutzerId,
    pub name: String,
    pub beschreibung: String,
    pub karten: Vec<KarteId>,
}

/// Ergebnis von Anlegen und Umbenennen eines Tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Benennung {
    Gespeichert(TestId),
    /// Der Name ist im Konto schon vergeben (`unique_together = [benutzer, name]`).
    NameVergeben,
}

/// Der Lernstoff: Blöcke, Karten, Schulfächer, Jahrgangsstufen (nur lesend; die Pflege kommt mit
/// der Verwaltung in Welle 5).
pub trait Lernstoff: Send + Sync + 'static {
    /// Ein Block mit Einordnung, `None`, wenn es ihn nicht gibt.
    fn lernblock(
        &self,
        id: LernblockId,
    ) -> impl Future<Output = Ergebnis<Option<EingeordneterBlock>>> + Send;
    /// Alle Blöcke, nach Name sortiert.
    fn lernbloecke(&self) -> impl Future<Output = Ergebnis<Vec<EingeordneterBlock>>> + Send;
    /// Die Karten eines Blocks, nach Begriff sortiert.
    fn karten_des_blocks(
        &self,
        block: LernblockId,
    ) -> impl Future<Output = Ergebnis<Vec<Karte>>> + Send;
    fn karte(&self, id: KarteId) -> impl Future<Output = Ergebnis<Option<Karte>>> + Send;
    /// Die vorhandenen unter den genannten Karten, nach Begriff sortiert.
    fn karten(&self, ids: &[KarteId]) -> impl Future<Output = Ergebnis<Vec<Karte>>> + Send;
    /// Alle Schulfächer, nach Name sortiert.
    fn schulfaecher(&self) -> impl Future<Output = Ergebnis<Vec<Schulfach>>> + Send;
    /// Alle Jahrgangsstufen, nach Stufe sortiert.
    fn jahrgangsstufen(&self) -> impl Future<Output = Ergebnis<Vec<Jahrgangsstufe>>> + Send;
    /// Ein Lehrwerk („Buch“), `None`, wenn es es nicht gibt.
    fn lehrwerk(&self, id: LehrwerkId) -> impl Future<Output = Ergebnis<Option<Lehrwerk>>> + Send;
    /// Eine Einheit („Kapitel“), `None`, wenn es sie nicht gibt.
    fn einheit(&self, id: EinheitId) -> impl Future<Output = Ergebnis<Option<Einheit>>> + Send;
}

/// Der persönliche Lernstand: Kartenstände, Antworten, Statistik, gewählte Blöcke.
pub trait Lernstand: Send + Sync + 'static {
    /// Die Stände der Karten; fehlende werden mit Stufe 1, heute fällig, angelegt
    /// (`get_or_create_for_user`). Reihenfolge wie `karten`.
    fn kartenstaende_sichern(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
        heute: NaiveDate,
    ) -> impl Future<Output = Ergebnis<Vec<Kartenstand>>> + Send;
    /// Die vorhandenen Stände der Karten, ohne neue anzulegen; Reihenfolge beliebig.
    fn kartenstaende(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
    ) -> impl Future<Output = Ergebnis<Vec<Kartenstand>>> + Send;
    /// Stände in einem Zug schreiben (anlegen oder ändern), etwa beim Zurücksetzen.
    fn kartenstaende_speichern(
        &self,
        staende: &[Kartenstand],
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Eine Antwort verbuchen, siehe [`Antwortbuchung`].
    fn antwort_buchen(&self, buchung: &Antwortbuchung)
    -> impl Future<Output = Ergebnis<()>> + Send;
    /// Die Antworten eines Kontos zu den Karten, nach Zeitstempel und Anlage sortiert.
    fn lernergebnisse(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
    ) -> impl Future<Output = Ergebnis<Vec<Lernergebnis>>> + Send;
    /// Die Antworten eines Kontos mit `von <= zeitstempel < bis`, auf Wunsch nur zu Karten der
    /// genannten Blöcke.
    fn lernergebnisse_zwischen(
        &self,
        benutzer: BenutzerId,
        von: Zeitpunkt,
        bis: Zeitpunkt,
        bloecke: Option<&[LernblockId]>,
    ) -> impl Future<Output = Ergebnis<Vec<Lernergebnis>>> + Send;
    /// Tagessummen eines Kontos für einen Block ab einem Tag.
    fn tagesstatistiken(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        ab: NaiveDate,
    ) -> impl Future<Output = Ergebnis<Vec<Tagesstatistik>>> + Send;
    /// Die Statistik eines Kontos; fehlt sie, wird sie angelegt.
    fn benutzerstatistik(
        &self,
        benutzer: BenutzerId,
    ) -> impl Future<Output = Ergebnis<Benutzerstatistik>> + Send;
    fn bevorzugten_modus_setzen(
        &self,
        benutzer: BenutzerId,
        modus: Lernmodus,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Die gewählten Blöcke eines Kontos in der Reihenfolge der Wahl.
    fn gewaehlte_bloecke(
        &self,
        benutzer: BenutzerId,
    ) -> impl Future<Output = Ergebnis<Vec<LernblockId>>> + Send;
    /// Blöcke dazu- und abwählen in einem Zug. Nicht vorhandene Blöcke unter `dazu` übergeht der
    /// Adapter; der Lernstand bleibt unberührt.
    fn blockwahl_aendern(
        &self,
        benutzer: BenutzerId,
        dazu: &[LernblockId],
        weg: &[LernblockId],
    ) -> impl Future<Output = Ergebnis<()>> + Send;
}

/// Die Konten, soweit die Fachlichkeit sie braucht (Anmeldung folgt in Welle 3).
pub trait Konten: Send + Sync + 'static {
    fn benutzer(&self, id: BenutzerId) -> impl Future<Output = Ergebnis<Option<Benutzer>>> + Send;
    /// Name und bevorzugte Jahrgangsstufe in einem Zug.
    fn profil_speichern(
        &self,
        benutzer: BenutzerId,
        vorname: &str,
        nachname: &str,
        jahrgangsstufe: Option<JahrgangsstufeId>,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
}

/// Die Übungssets eines Kontos. Jede Methode nimmt das Konto mit: ein fremder Test ist
/// unsichtbar (`None`), nie verboten.
pub trait Uebungssets: Send + Sync + 'static {
    /// Die Tests des Kontos, nach Name sortiert.
    fn tests(&self, benutzer: BenutzerId) -> impl Future<Output = Ergebnis<Vec<Test>>> + Send;
    fn test(
        &self,
        benutzer: BenutzerId,
        id: TestId,
    ) -> impl Future<Output = Ergebnis<Option<Test>>> + Send;
    fn test_anlegen(
        &self,
        benutzer: BenutzerId,
        name: &str,
        beschreibung: &str,
    ) -> impl Future<Output = Ergebnis<Benennung>> + Send;
    /// Der Test mit diesem Namen; fehlt er, wird er ohne Beschreibung angelegt
    /// (`get_or_create`).
    fn test_mit_namen(
        &self,
        benutzer: BenutzerId,
        name: &str,
    ) -> impl Future<Output = Ergebnis<TestId>> + Send;
    fn test_aendern(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        name: &str,
        beschreibung: &str,
    ) -> impl Future<Output = Ergebnis<Benennung>> + Send;
    fn test_loeschen(
        &self,
        benutzer: BenutzerId,
        id: TestId,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Karten aufnehmen; schon enthaltene bleiben einmal drin. Rückgabe: wie viele neu sind.
    fn karten_aufnehmen(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        karten: &[KarteId],
    ) -> impl Future<Output = Ergebnis<usize>> + Send;
    fn karte_herausnehmen(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        karte: KarteId,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
}

/// Was die Anmeldung über ein Konto wissen muss (`auth_user`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anmeldekonto {
    pub id: BenutzerId,
    /// Der gespeicherte Wert im Django-Format (`pbkdf2_sha256$…`).
    pub kennwort_hash: String,
    /// `is_active`: Gesperrte Konten kommen nicht hinein (Djangos `ModelBackend`).
    pub aktiv: bool,
}

/// Das Konto einer gültigen Sitzung samt der Pflicht zum Kennwortwechsel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sitzungskonto {
    pub benutzer: Benutzer,
    pub muss_passwort_aendern: bool,
    /// Die Sitzungswerte der Oberfläche als JSON-Text (`rs_sitzung.daten`); der Web-Adapter
    /// liest und schreibt sie, die Domain sieht nur den Text.
    pub daten: String,
}

/// Anmeldung und Sitzungen (ADR 0002). Gespeichert wird nur der SHA-256 des Sitzungs-Tokens; den
/// rechnet der Web-Adapter (`chassis-sitzung`). Kennwörter prüft und hasht der Web-Adapter
/// (`chassis-zugang`); hier liegen nur die gespeicherten Werte.
pub trait Zugang: Send + Sync + 'static {
    /// Das Konto zum Benutzernamen (genau, wie Djangos `ModelBackend`), auch ein gesperrtes.
    fn anmeldekonto(
        &self,
        benutzername: &str,
    ) -> impl Future<Output = Ergebnis<Option<Anmeldekonto>>> + Send;
    /// Eine Sitzung anlegen und `last_login` setzen, in einem Zug.
    fn sitzung_eroeffnen(
        &self,
        benutzer: BenutzerId,
        token_hash: &str,
        ablauf: Zeitpunkt,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Das Konto der Sitzung, wenn sie zu `jetzt` gilt und das Konto aktiv ist; sonst `None`.
    fn sitzungskonto(
        &self,
        token_hash: &str,
        jetzt: Zeitpunkt,
    ) -> impl Future<Output = Ergebnis<Option<Sitzungskonto>>> + Send;
    /// Die Sitzungswerte (JSON-Text) einer Sitzung ersetzen; eine unbekannte ist kein Fehler.
    fn sitzungsdaten_setzen(
        &self,
        token_hash: &str,
        daten: &str,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Die Sitzung beenden; eine unbekannte ist kein Fehler.
    fn sitzung_beenden(&self, token_hash: &str) -> impl Future<Output = Ergebnis<()>> + Send;
    /// Der gespeicherte Kennwort-Wert eines Kontos.
    fn kennwort_hash(
        &self,
        benutzer: BenutzerId,
    ) -> impl Future<Output = Ergebnis<Option<String>>> + Send;
    /// Neues Kennwort setzen, die Pflicht zum Wechsel aufheben und alle anderen Sitzungen des
    /// Kontos beenden (Djangos `update_session_auth_hash`: nur die eigene bleibt), in einem Zug.
    fn kennwort_setzen(
        &self,
        benutzer: BenutzerId,
        kennwort_hash: &str,
        behalten: &str,
    ) -> impl Future<Output = Ergebnis<()>> + Send;
}

/// Alle Bestands-Ports zusammen; Vertragstests laufen je Gruppe gegen jeden Adapter.
pub trait Bestaende:
    Lernstoff
    + Lernstand
    + Konten
    + Uebungssets
    + Zugang
    + Offline
    + Pflege
    + Kontenpflege
    + Sicherung
    + Einspielen
{
}

impl<
    T: Lernstoff
        + Lernstand
        + Konten
        + Uebungssets
        + Zugang
        + Offline
        + Pflege
        + Kontenpflege
        + Sicherung
        + Einspielen,
> Bestaende for T
{
}

/// Alles Unreine: Uhr und Zufall. `umwelt-test` setzt beides fest, `app` echt um.
pub trait Umwelt: Send + Sync + 'static {
    /// Jetzt in UTC.
    fn jetzt(&self) -> Zeitpunkt;
    /// Der heutige Tag in der Zeitzone des Dienstes (Django: `TIME_ZONE = "Europe/Berlin"`,
    /// `date.today()`).
    fn heute(&self) -> NaiveDate;
    /// Beginn und Ende eines Tages der Zeitzone des Dienstes in UTC (`zeitstempel__date`).
    fn tagesgrenzen(&self, tag: NaiveDate) -> (Zeitpunkt, Zeitpunkt);
    /// Eine Zufallszahl in `0..grenze` (gleichverteilt); `grenze` ist mindestens 1.
    fn zufallszahl(&self, grenze: usize) -> usize;
}
