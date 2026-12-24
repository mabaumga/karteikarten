//! Die Fassade der Anwendung: der einzige Weg des Web-Adapters in die Domain (wie SwimManager
//! ADR 0008).
//!
//! `Anwendung` hält Bestand und Umwelt in **privaten** Feldern. Wer sie bekommt, kann nur die
//! Anwendungsfälle aufrufen, die hier als Methoden stehen, nie einen Port. Die Methoden
//! delegieren dünn an die Funktionen der Nachbarmodule, eine je Anwendungsfall.

use std::sync::Arc;

use super::auswertung::{self, Blockauswertung, Fortschrittsseite, Startseite};
use super::blockauswahl::{self, Auswahlfilter, Blockauswahl, Profilergebnis, Profilseite};
use super::lernen::{
    self, Blockabfrage, Blockseite, Kartenauswahl, Kombiniert, Moduswahl, Testabfrage, Tippergebnis,
};
use super::uebungssets::{self, Testeintrag, Testpflege, Testseite, Uebernahme, Ziel};
use crate::abfrage::{Auswahlergebnis, Lernsitzung};
use crate::id::{BenutzerId, KarteId, LernblockId, SchulfachId, TestId};
use crate::leitner::Kartenstand;
use crate::lernmodus::Lernmodus;
use crate::lernstoff::EingeordneterBlock;
use crate::ports::{Bestaende, Ergebnis, Test, Umwelt};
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
}
