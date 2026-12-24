//! Die Fassade der Anwendung: der einzige Weg des Web-Adapters in die Domain (wie SwimManager
//! ADR 0008).
//!
//! `Anwendung` hält Bestand und Umwelt in **privaten** Feldern. Wer sie bekommt, kann nur die
//! Anwendungsfälle aufrufen, die hier als Methoden stehen, nie einen Port. Die Methoden
//! delegieren dünn an die Funktionen der Nachbarmodule, eine je Anwendungsfall.

use std::sync::Arc;

use super::abgleich::{self, Offlineabzug};
use super::auswertung::{self, Blockauswertung, Fortschrittsseite, Startseite};
use super::blockauswahl::{self, Auswahlfilter, Blockauswahl, Profilergebnis, Profilseite};
use super::einspielen::{self, Einspielausgang, Herkunft, Vorschau};
use super::kontenpflege::{self, Buchzeile, Kontoformular, Loeschung};
use super::lernen::{
    self, Blockabfrage, Blockseite, Kartenauswahl, Kombiniert, Moduswahl, Offlineblock,
    Testabfrage, Tippergebnis,
};
use super::uebungssets::{self, Testeintrag, Testpflege, Testseite, Uebernahme, Ziel};
use super::verwaltung::{
    self, Blockformular, Buchansicht, Buchformular, Importbericht, Kapitelansicht, Kapitelformular,
    Kartenergebnis, Kartenzeile,
};
use super::zugang;
use crate::abfrage::{Auswahlergebnis, Lernsitzung};
use crate::id::{BenutzerId, EinheitId, KarteId, LehrwerkId, LernblockId, SchulfachId, TestId};
use crate::leitner::Kartenstand;
use crate::lerninhalt::Lerninhalt;
use crate::lernmodus::Lernmodus;
use crate::lernstoff::{EingeordneterBlock, Einheit, Karte, Lehrwerk};
use crate::ports::{
    Anmeldekonto, Benutzer, Bestaende, Buch, Einspielplan, Ergebnis, Exportbuch, Kapitel,
    Kartendaten, Konto, Kontoanlage, Sitzungskonto, Test, Umwelt, Zeitpunkt,
};
use crate::statistik::Auswertung;

/// Die Anwendungsfälle auf einem Bestand und einer Umwelt.
pub struct Anwendung<B, U> {
    bestand: Arc<B>,
    umwelt: Arc<U>,
}

impl<B, U> Clone for Anwendung<B, U> {
    fn clone(&self) -> Self {
        Self {
            bestand: Arc::clone(&self.bestand),
            umwelt: Arc::clone(&self.umwelt),
        }
    }
}

impl<B: Bestaende, U: Umwelt> Anwendung<B, U> {
    pub fn neu(bestand: Arc<B>, umwelt: Arc<U>) -> Self {
        Self { bestand, umwelt }
    }

    // --- Lernen ---------------------------------------------------------------------------

    pub async fn blockseite(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        sitzung: &Lernsitzung,
    ) -> Ergebnis<Option<Blockseite>> {
        lernen::blockseite(&*self.bestand, &*self.umwelt, benutzer, block, sitzung).await
    }

    pub async fn block_abfragen(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        modus: Lernmodus,
        tippen_rueckwaerts: bool,
        sitzung: &mut Lernsitzung,
    ) -> Ergebnis<Option<Blockabfrage>> {
        lernen::block_abfragen(
            &*self.bestand,
            &*self.umwelt,
            benutzer,
            block,
            modus,
            tippen_rueckwaerts,
            sitzung,
        )
        .await
    }

    pub async fn kombinierte_bloecke(
        &self,
        benutzer: BenutzerId,
        genannt: &[LernblockId],
    ) -> Ergebnis<Vec<EingeordneterBlock>> {
        lernen::kombinierte_bloecke(&*self.bestand, benutzer, genannt).await
    }

    pub async fn kombiniert_abfragen(
        &self,
        benutzer: BenutzerId,
        genannt: &[LernblockId],
        modus: Lernmodus,
        sitzung: &mut Lernsitzung,
    ) -> Ergebnis<Kombiniert> {
        lernen::kombiniert_abfragen(
            &*self.bestand,
            &*self.umwelt,
            benutzer,
            genannt,
            modus,
            sitzung,
        )
        .await
    }

    pub async fn test_abfragen(
        &self,
        benutzer: BenutzerId,
        test: TestId,
        modus: &str,
        sitzung: &mut Lernsitzung,
    ) -> Ergebnis<Option<Testabfrage>> {
        lernen::test_abfragen(
            &*self.bestand,
            &*self.umwelt,
            benutzer,
            test,
            modus,
            sitzung,
        )
        .await
    }

    pub async fn antwort_verbuchen(
        &self,
        benutzer: BenutzerId,
        karte: KarteId,
        richtig: bool,
        modus: &str,
    ) -> Ergebnis<Option<Kartenstand>> {
        lernen::antwort_verbuchen(
            &*self.bestand,
            &*self.umwelt,
            benutzer,
            karte,
            richtig,
            modus,
        )
        .await
    }

    pub async fn tipp_antwort(
        &self,
        benutzer: BenutzerId,
        karte: KarteId,
        eingabe: &str,
        rueckwaerts: bool,
    ) -> Ergebnis<Option<Tippergebnis>> {
        lernen::tipp_antwort(
            &*self.bestand,
            &*self.umwelt,
            benutzer,
            karte,
            eingabe,
            rueckwaerts,
        )
        .await
    }

    pub async fn block_zuruecksetzen(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        sitzung: &Lernsitzung,
    ) -> Ergebnis<Option<()>> {
        lernen::block_zuruecksetzen(&*self.bestand, &*self.umwelt, benutzer, block, sitzung).await
    }

    pub async fn kombiniert_zuruecksetzen(
        &self,
        benutzer: BenutzerId,
        genannt: &[LernblockId],
    ) -> Ergebnis<()> {
        lernen::kombiniert_zuruecksetzen(&*self.bestand, &*self.umwelt, benutzer, genannt).await
    }

    pub async fn test_zuruecksetzen(
        &self,
        benutzer: BenutzerId,
        test: TestId,
    ) -> Ergebnis<Option<()>> {
        lernen::test_zuruecksetzen(&*self.bestand, &*self.umwelt, benutzer, test).await
    }

    pub async fn startmodus(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
    ) -> Ergebnis<Option<Lernmodus>> {
        lernen::startmodus(&*self.bestand, benutzer, block).await
    }

    pub async fn modusauswahl(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
    ) -> Ergebnis<Option<(EingeordneterBlock, Vec<Moduswahl>)>> {
        lernen::modusauswahl(&*self.bestand, benutzer, block).await
    }

    pub async fn modus_waehlen(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        schluessel: &str,
    ) -> Ergebnis<Option<()>> {
        lernen::modus_waehlen(&*self.bestand, benutzer, block, schluessel).await
    }

    pub async fn offline_bloecke(&self, benutzer: BenutzerId) -> Ergebnis<Vec<Offlineblock>> {
        lernen::offline_bloecke(&*self.bestand, benutzer).await
    }

    pub async fn alles_lernen(
        &self,
        benutzer: BenutzerId,
    ) -> Ergebnis<Option<(Lernmodus, Vec<LernblockId>)>> {
        lernen::alles_lernen(&*self.bestand, benutzer).await
    }

    pub async fn kartenauswahl(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        nur_problem: bool,
        sitzung: &Lernsitzung,
    ) -> Ergebnis<Option<Kartenauswahl>> {
        lernen::kartenauswahl(
            &*self.bestand,
            &*self.umwelt,
            benutzer,
            block,
            nur_problem,
            sitzung,
        )
        .await
    }

    pub async fn kartenauswahl_setzen(
        &self,
        block: LernblockId,
        gewaehlt: &[KarteId],
        sitzung: &mut Lernsitzung,
    ) -> Ergebnis<Option<Auswahlergebnis>> {
        lernen::kartenauswahl_setzen(&*self.bestand, block, gewaehlt, sitzung).await
    }

    pub async fn kartenauswahl_aufheben(
        &self,
        block: LernblockId,
        sitzung: &mut Lernsitzung,
    ) -> Ergebnis<Option<bool>> {
        lernen::kartenauswahl_aufheben(&*self.bestand, block, sitzung).await
    }

    // --- Offline-Abgleich (Welle 4) ------------------------------------------------------

    pub async fn offline_abzug(
        &self,
        benutzer: BenutzerId,
        genannt: &[LernblockId],
    ) -> Ergebnis<Offlineabzug> {
        abgleich::offline_abzug(&*self.bestand, &*self.umwelt, benutzer, genannt).await
    }

    // --- Übungssets -----------------------------------------------------------------------

    pub async fn testliste(&self, benutzer: BenutzerId) -> Ergebnis<Vec<Testeintrag>> {
        uebungssets::testliste(&*self.bestand, &*self.umwelt, benutzer).await
    }

    pub async fn test_anlegen(
        &self,
        benutzer: BenutzerId,
        name: &str,
        beschreibung: &str,
    ) -> Ergebnis<Testpflege> {
        uebungssets::test_anlegen(&*self.bestand, benutzer, name, beschreibung).await
    }

    pub async fn test_aendern(
        &self,
        benutzer: BenutzerId,
        test: TestId,
        name: &str,
        beschreibung: &str,
    ) -> Ergebnis<Option<Testpflege>> {
        uebungssets::test_aendern(&*self.bestand, benutzer, test, name, beschreibung).await
    }

    /// Ein eigener Test zum Bearbeiten (`test_edit`, GET).
    pub async fn eigener_test(&self, benutzer: BenutzerId, test: TestId) -> Ergebnis<Option<Test>> {
        self.bestand.test(benutzer, test).await
    }

    pub async fn test_loeschen(
        &self,
        benutzer: BenutzerId,
        test: TestId,
    ) -> Ergebnis<Option<String>> {
        uebungssets::test_loeschen(&*self.bestand, benutzer, test).await
    }

    pub async fn testseite(
        &self,
        benutzer: BenutzerId,
        test: TestId,
    ) -> Ergebnis<Option<Testseite>> {
        uebungssets::testseite(&*self.bestand, &*self.umwelt, benutzer, test).await
    }

    pub async fn test_startmodus(
        &self,
        benutzer: BenutzerId,
        test: TestId,
    ) -> Ergebnis<Option<Lernmodus>> {
        uebungssets::test_startmodus(&*self.bestand, benutzer, test).await
    }

    pub async fn karten_uebernehmen(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        karten: &[KarteId],
        ziel: Ziel,
    ) -> Ergebnis<Uebernahme> {
        uebungssets::karten_uebernehmen(&*self.bestand, benutzer, block, karten, ziel).await
    }

    pub async fn karte_herausnehmen(
        &self,
        benutzer: BenutzerId,
        test: TestId,
        karte: KarteId,
    ) -> Ergebnis<Option<()>> {
        uebungssets::karte_herausnehmen(&*self.bestand, benutzer, test, karte).await
    }

    pub async fn testfortschritt(
        &self,
        benutzer: BenutzerId,
        test: TestId,
    ) -> Ergebnis<Option<(Test, Auswertung)>> {
        uebungssets::testfortschritt(&*self.bestand, &*self.umwelt, benutzer, test).await
    }

    // --- Auswertung -----------------------------------------------------------------------

    pub async fn startseite(
        &self,
        benutzer: BenutzerId,
        filter: Option<SchulfachId>,
    ) -> Ergebnis<Startseite> {
        auswertung::startseite(&*self.bestand, &*self.umwelt, benutzer, filter).await
    }

    pub async fn fortschrittsseite(&self, benutzer: BenutzerId) -> Ergebnis<Fortschrittsseite> {
        auswertung::fortschrittsseite(&*self.bestand, &*self.umwelt, benutzer).await
    }

    pub async fn block_auswerten(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
    ) -> Ergebnis<Option<Blockauswertung>> {
        auswertung::block_auswerten(&*self.bestand, &*self.umwelt, benutzer, block).await
    }

    // --- Blockauswahl und Profil ----------------------------------------------------------

    pub async fn blockauswahl(
        &self,
        benutzer: BenutzerId,
        filter: &Auswahlfilter,
    ) -> Ergebnis<Blockauswahl> {
        blockauswahl::blockauswahl(&*self.bestand, benutzer, filter).await
    }

    pub async fn blockwahl_speichern(
        &self,
        benutzer: BenutzerId,
        gewaehlt: &[LernblockId],
        sichtbar: &[LernblockId],
    ) -> Ergebnis<usize> {
        blockauswahl::blockwahl_speichern(&*self.bestand, benutzer, gewaehlt, sichtbar).await
    }

    pub async fn profilseite(&self, benutzer: BenutzerId) -> Ergebnis<Option<Profilseite>> {
        blockauswahl::profilseite(&*self.bestand, benutzer).await
    }

    pub async fn profil_speichern(
        &self,
        benutzer: BenutzerId,
        vorname: &str,
        nachname: &str,
        stufe: &str,
    ) -> Ergebnis<Profilergebnis> {
        blockauswahl::profil_speichern(&*self.bestand, benutzer, vorname, nachname, stufe).await
    }

    // --- Verwaltung (Paket 5d) --------------------------------------------------------

    pub async fn buecher_mit_kapiteln(&self) -> Ergebnis<Vec<(Buch, Vec<Kapitel>)>> {
        verwaltung::buecher_mit_kapiteln(&*self.bestand).await
    }

    pub async fn block_anlegen(
        &self,
        benutzer: BenutzerId,
        f: &Blockformular,
    ) -> Ergebnis<Option<LernblockId>> {
        verwaltung::block_anlegen(&*self.bestand, &*self.umwelt, benutzer, f).await
    }

    pub async fn block_aendern(&self, id: LernblockId, f: &Blockformular) -> Ergebnis<Option<()>> {
        verwaltung::block_aendern(&*self.bestand, &*self.umwelt, id, f).await
    }

    pub async fn block_loeschen(&self, id: LernblockId) -> Ergebnis<Option<()>> {
        verwaltung::block_loeschen(&*self.bestand, id).await
    }

    pub async fn kartenliste(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        suche: &str,
    ) -> Ergebnis<Option<(EingeordneterBlock, Vec<Kartenzeile>)>> {
        verwaltung::kartenliste(&*self.bestand, benutzer, block, suche).await
    }

    pub async fn karte_anlegen(
        &self,
        block: LernblockId,
        d: &Kartendaten,
    ) -> Ergebnis<Option<Kartenergebnis>> {
        verwaltung::karte_anlegen(&*self.bestand, &*self.umwelt, block, d).await
    }

    pub async fn karte_aendern(
        &self,
        id: KarteId,
        d: &Kartendaten,
    ) -> Ergebnis<Option<Kartenergebnis>> {
        verwaltung::karte_aendern(&*self.bestand, &*self.umwelt, id, d).await
    }

    pub async fn karte_loeschen(&self, id: KarteId) -> Ergebnis<Option<LernblockId>> {
        verwaltung::karte_loeschen(&*self.bestand, id).await
    }

    pub async fn csv_importieren(
        &self,
        block: LernblockId,
        roh: &[u8],
        kopfzeile: bool,
    ) -> Ergebnis<Option<Importbericht>> {
        verwaltung::csv_importieren(&*self.bestand, &*self.umwelt, block, roh, kopfzeile).await
    }

    pub async fn buecherliste(&self) -> Ergebnis<(Vec<Buchansicht>, usize)> {
        verwaltung::buecherliste(&*self.bestand).await
    }

    pub async fn buch(&self, id: LehrwerkId) -> Ergebnis<Option<Buch>> {
        verwaltung::buch(&*self.bestand, id).await
    }

    pub async fn buchseite(
        &self,
        id: LehrwerkId,
    ) -> Ergebnis<Option<(Buchansicht, Vec<Kapitelansicht>)>> {
        verwaltung::buchseite(&*self.bestand, id).await
    }

    pub async fn buch_speichern(
        &self,
        ziel: Option<LehrwerkId>,
        f: &Buchformular,
    ) -> Ergebnis<Result<LehrwerkId, String>> {
        verwaltung::buch_speichern(&*self.bestand, &*self.umwelt, ziel, f).await
    }

    pub async fn buch_loeschen(&self, id: LehrwerkId) -> Ergebnis<Option<Result<String, String>>> {
        verwaltung::buch_loeschen(&*self.bestand, id).await
    }

    pub async fn kapitel(&self, id: EinheitId) -> Ergebnis<Option<Kapitel>> {
        crate::ports::Pflege::kapitel(&*self.bestand, id).await
    }

    pub async fn kapitel_des_buchs(&self, buch: LehrwerkId) -> Ergebnis<Vec<Kapitel>> {
        crate::ports::Pflege::kapitel_des_buchs(&*self.bestand, buch).await
    }

    pub async fn kapitel_speichern(
        &self,
        buch: LehrwerkId,
        ziel: Option<EinheitId>,
        f: &Kapitelformular,
    ) -> Ergebnis<Result<String, String>> {
        verwaltung::kapitel_speichern(&*self.bestand, buch, ziel, f).await
    }

    pub async fn kapitel_loeschen(
        &self,
        id: EinheitId,
    ) -> Ergebnis<Option<(LehrwerkId, Result<String, String>)>> {
        verwaltung::kapitel_loeschen(&*self.bestand, id).await
    }

    pub async fn schulfaecher(&self) -> Ergebnis<Vec<crate::lernstoff::Schulfach>> {
        crate::ports::Lernstoff::schulfaecher(&*self.bestand).await
    }

    pub async fn jahrgangsstufen(&self) -> Ergebnis<Vec<crate::lernstoff::Jahrgangsstufe>> {
        crate::ports::Lernstoff::jahrgangsstufen(&*self.bestand).await
    }

    // --- Anmeldung und Sitzung (ADR 0002) -----------------------------------------------

    /// Jetzt in UTC, aus der Umwelt (Ablauf von Sitzungen).
    pub fn jetzt(&self) -> Zeitpunkt {
        self.umwelt.jetzt()
    }

    /// Das aktive Konto zum Benutzernamen; gesperrte und unbekannte sind `None`.
    pub async fn anmeldekonto(&self, benutzername: &str) -> Ergebnis<Option<Anmeldekonto>> {
        zugang::anmeldekonto(&*self.bestand, benutzername).await
    }

    pub async fn sitzung_eroeffnen(
        &self,
        benutzer: BenutzerId,
        token_hash: &str,
        ablauf: Zeitpunkt,
    ) -> Ergebnis<()> {
        zugang::sitzung_eroeffnen(&*self.bestand, &*self.umwelt, benutzer, token_hash, ablauf).await
    }

    /// Das Konto der Sitzung, wenn sie gilt.
    pub async fn angemeldet(&self, token_hash: &str) -> Ergebnis<Option<Sitzungskonto>> {
        zugang::angemeldet(&*self.bestand, &*self.umwelt, token_hash).await
    }

    /// Die Sitzungswerte der Oberfläche (JSON-Text) einer Sitzung ersetzen.
    pub async fn sitzungsdaten_speichern(&self, token_hash: &str, daten: &str) -> Ergebnis<()> {
        crate::ports::Zugang::sitzungsdaten_setzen(&*self.bestand, token_hash, daten).await
    }

    /// Der Tag eines Zeitpunkts in der Zeitzone des Dienstes (Anzeige wie Djangos `|date`).
    pub fn lokaler_tag(&self, zeitpunkt: Zeitpunkt) -> chrono::NaiveDate {
        let utc = zeitpunkt.date();
        [utc.pred_opt(), Some(utc), utc.succ_opt()]
            .into_iter()
            .flatten()
            .find(|tag| {
                let (von, bis) = self.umwelt.tagesgrenzen(*tag);
                von <= zeitpunkt && zeitpunkt < bis
            })
            .unwrap_or(utc)
    }

    /// Der heutige Tag in der Zeitzone des Dienstes.
    pub fn heute(&self) -> chrono::NaiveDate {
        self.umwelt.heute()
    }

    pub async fn abmelden(&self, token_hash: &str) -> Ergebnis<()> {
        crate::ports::Zugang::sitzung_beenden(&*self.bestand, token_hash).await
    }

    pub async fn kennwort_hash(&self, benutzer: BenutzerId) -> Ergebnis<Option<String>> {
        crate::ports::Zugang::kennwort_hash(&*self.bestand, benutzer).await
    }

    /// Neues Kennwort (schon gehasht) speichern; die eigene Sitzung bleibt, andere enden.
    pub async fn kennwort_speichern(
        &self,
        benutzer: BenutzerId,
        kennwort_hash: &str,
        eigene_sitzung: &str,
    ) -> Ergebnis<()> {
        crate::ports::Zugang::kennwort_setzen(
            &*self.bestand,
            benutzer,
            kennwort_hash,
            eigene_sitzung,
        )
        .await
    }

    // --- Nachschlagen für die Seitenhüllen (404 je Objekt) ------------------------------

    pub async fn lernblock(&self, id: LernblockId) -> Ergebnis<Option<EingeordneterBlock>> {
        crate::ports::Lernstoff::lernblock(&*self.bestand, id).await
    }

    pub async fn karte(&self, id: KarteId) -> Ergebnis<Option<Karte>> {
        crate::ports::Lernstoff::karte(&*self.bestand, id).await
    }

    pub async fn lehrwerk(&self, id: LehrwerkId) -> Ergebnis<Option<Lehrwerk>> {
        crate::ports::Lernstoff::lehrwerk(&*self.bestand, id).await
    }

    pub async fn einheit(&self, id: EinheitId) -> Ergebnis<Option<Einheit>> {
        crate::ports::Lernstoff::einheit(&*self.bestand, id).await
    }

    pub async fn konto(&self, id: BenutzerId) -> Ergebnis<Option<Benutzer>> {
        crate::ports::Konten::benutzer(&*self.bestand, id).await
    }

    // --- Benutzerverwaltung und Sicherung (Paket 5e) ------------------------------------

    pub async fn konten(&self) -> Ergebnis<Vec<Konto>> {
        kontenpflege::konten(&*self.bestand).await
    }

    pub async fn konto_mit_statistik(&self, id: BenutzerId) -> Ergebnis<Option<Konto>> {
        kontenpflege::konto(&*self.bestand, id).await
    }

    pub async fn konto_anlegen_pruefen(&self, f: &Kontoformular) -> Ergebnis<Vec<&'static str>> {
        kontenpflege::anlegen_pruefen(&*self.bestand, f).await
    }

    /// Legt das Konto an; `kennwort_hash` ist das gehashte, getrimmte Kennwort.
    pub async fn konto_anlegen(
        &self,
        f: &Kontoformular,
        kennwort_hash: String,
    ) -> Ergebnis<Kontoanlage> {
        kontenpflege::anlegen(&*self.bestand, &*self.umwelt, f, kennwort_hash).await
    }

    pub fn konto_aendern_pruefen(&self, f: &Kontoformular) -> Vec<&'static str> {
        kontenpflege::aendern_pruefen(f)
    }

    /// Ändert das Konto; `false`: gibt es nicht. Ein neues Kennwort beendet alle Sitzungen.
    pub async fn konto_aendern(
        &self,
        id: BenutzerId,
        f: &Kontoformular,
        kennwort_hash: Option<String>,
    ) -> Ergebnis<bool> {
        kontenpflege::aendern(&*self.bestand, id, f, kennwort_hash).await
    }

    pub async fn konto_loeschen(
        &self,
        eigenes: BenutzerId,
        id: BenutzerId,
    ) -> Ergebnis<Option<Loeschung>> {
        kontenpflege::loeschen(&*self.bestand, eigenes, id).await
    }

    /// Die Übersicht der Sicherungsseite: Bücher mit Karten und die Summe aller Karten.
    pub async fn sicherung_uebersicht(&self) -> Ergebnis<(Vec<Buchzeile>, usize)> {
        kontenpflege::uebersicht(&*self.bestand).await
    }

    // --- JSON-Upload (Paket 5f) -------------------------------------------------------------

    /// Was das Einspielen einer geprüften Datei ändern würde; schreibt nichts.
    pub async fn einspiel_vorschau(
        &self,
        inhalt: &Lerninhalt,
        herkunft: &Herkunft,
    ) -> Ergebnis<Vorschau> {
        einspielen::vorschau(&*self.bestand, inhalt, herkunft).await
    }

    /// Die bestätigte Vorschau einspielen (`entfernen`: fehlende Karten ausdrücklich entfernen).
    pub async fn einspielen(
        &self,
        inhalt: &Lerninhalt,
        herkunft: &Herkunft,
        gezeigt: &Einspielplan,
        entfernen: bool,
    ) -> Ergebnis<Einspielausgang> {
        einspielen::einspielen(
            &*self.bestand,
            &*self.umwelt,
            inhalt,
            herkunft,
            gezeigt,
            entfernen,
        )
        .await
    }

    /// Die Bücher mit mindestens einer Karte, bereit zur Sicherung.
    pub async fn sicherungsinhalt(&self) -> Ergebnis<Vec<Exportbuch>> {
        kontenpflege::sicherungsinhalt(&*self.bestand).await
    }

    /// Die Wanduhrzeit eines Zeitpunkts in der Zeitzone des Dienstes: Abstand zum lokalen
    /// Mitternacht des Tages; an den zwei Tagen der Zeitumstellung stimmt sie nach dem Wechsel
    /// um eine Stunde nicht (nur für Dateinamen und Anzeige der Sicherung).
    pub fn lokale_zeit(&self, zeitpunkt: Zeitpunkt) -> Zeitpunkt {
        let tag = self.lokaler_tag(zeitpunkt);
        let (von, _) = self.umwelt.tagesgrenzen(tag);
        tag.and_time(chrono::NaiveTime::MIN) + (zeitpunkt - von)
    }

    pub fn dateiname_buch(&self, buch: &Exportbuch, zeitstempel: &str) -> String {
        kontenpflege::dateiname_buch(buch, zeitstempel)
    }

    pub fn dateiname_komplett(&self, zeitstempel: &str) -> String {
        kontenpflege::dateiname_komplett(zeitstempel)
    }
}
