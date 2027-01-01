//! Regeln der Abfrage: welche Karte als nächste kommt, die Sitzungsleiste und die temporäre
//! Kartenauswahl („Subblock“). Der Zustand dazu liegt in der Sitzung des Kontos
//! ([`Lernsitzung`]); der Web-Adapter hält ihn, die Domain ändert ihn.

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;

use crate::id::{KarteId, LernblockId};
use crate::leitner::Kartenstand;
use crate::lernstoff::Karte;
use crate::ports::Umwelt;
use crate::statistik::quote;

/// Höchstzahl fälliger Karten einer Blockabfrage (`_get_faellige_karten`, `limit=20`).
pub const GRENZE_BLOCK: usize = 20;
/// Höchstzahl über mehrere Blöcke und in Tests (`limit=50`).
pub const GRENZE_MEHRERE: usize = 50;

/// Fortschritt der laufenden Abfrage (`lernsitzung` in der Django-Sitzung).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Leiste {
    pub schluessel: String,
    pub gesamt: usize,
}

/// Was die Sitzung eines Kontos für das Lernen trägt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Lernsitzung {
    /// Temporäre Auswahl je Block (`kartenauswahl`); fehlt ein Block, gilt der ganze.
    pub kartenauswahl: BTreeMap<LernblockId, BTreeSet<KarteId>>,
    /// Die zuletzt gezeigte Karte (`letzte_karte`), gegen sofortige Wiederholung.
    pub letzte_karte: Option<KarteId>,
    pub leiste: Option<Leiste>,
}

impl Lernsitzung {
    /// Die Auswahl eines Blocks; `None` heißt: der ganze Block.
    pub fn auswahl(&self, block: LernblockId) -> Option<&BTreeSet<KarteId>> {
        self.kartenauswahl.get(&block)
    }
}

/// Wie weit die Abfrage ist, für die Leiste in der Kopfzeile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fortschritt {
    pub gesamt: usize,
    pub erledigt: usize,
    pub prozent: i64,
}

/// Die Gesamtzahl wird beim ersten Aufruf einer Sitzung festgehalten und steigt nur, wenn mehr
/// Karten fällig werden; falsch beantwortete Karten bringen die Leiste nicht voran
/// (`_sitzungsfortschritt`).
pub fn sitzungsfortschritt(
    sitzung: &mut Lernsitzung,
    schluessel: &str,
    verbleibend: usize,
) -> Fortschritt {
    let leiste = match sitzung.leiste.take() {
        Some(l) if l.schluessel == schluessel => Leiste {
            gesamt: l.gesamt.max(verbleibend),
            ..l
        },
        _ => Leiste {
            schluessel: schluessel.to_string(),
            gesamt: verbleibend,
        },
    };
    let gesamt = leiste.gesamt;
    sitzung.leiste = Some(leiste);
    let nenner = if gesamt == 0 { 1 } else { gesamt };
    let erledigt = nenner.saturating_sub(verbleibend);
    Fortschritt {
        gesamt,
        erledigt,
        prozent: quote(erledigt, nenner),
    }
}

/// Mischt in place (Fisher-Yates mit dem Zufall der Umwelt).
pub fn mischen<T, U: Umwelt>(umwelt: &U, liste: &mut [T]) {
    for i in (1..liste.len()).rev() {
        let j = umwelt.zufallszahl(i + 1);
        liste.swap(i, j);
    }
}

/// Bis zu `anzahl` verschiedene Einträge in zufälliger Reihenfolge (`random.sample`).
pub fn stichprobe<T: Clone, U: Umwelt>(umwelt: &U, liste: &[T], anzahl: usize) -> Vec<T> {
    let mut kopie = liste.to_vec();
    mischen(umwelt, &mut kopie);
    kopie.truncate(anzahl);
    kopie
}

/// Die fälligen Karten: niedrige Stufe zuerst, innerhalb einer Stufe zufällig, höchstens
/// `grenze` (`_mischen_nach_fach`). Gemischt wird bei jedem Aufruf neu.
pub fn faellige<U: Umwelt>(
    umwelt: &U,
    karten: Vec<(Karte, Kartenstand)>,
    heute: NaiveDate,
    grenze: usize,
) -> Vec<(Karte, Kartenstand)> {
    let mut faellig: Vec<_> = karten
        .into_iter()
        .filter(|(_, stand)| stand.ist_faellig(heute))
        .collect();
    mischen(umwelt, &mut faellig);
    faellig.sort_by_key(|(_, stand)| stand.stufe);
    faellig.truncate(grenze);
    faellig
}

/// Die nächste Karte, mit Sperre gegen sofortige Wiederholung: die zuletzt gezeigte kommt nicht
/// direkt noch einmal, solange es eine andere gibt (`_naechste_karte`). Merkt sich die Wahl.
pub fn naechste_karte(
    sitzung: &mut Lernsitzung,
    faellige: &[(Karte, Kartenstand)],
) -> Option<(Karte, Kartenstand)> {
    let letzte = sitzung.letzte_karte;
    let wahl = faellige
        .iter()
        .find(|(k, _)| Some(k.id) != letzte)
        .or_else(|| faellige.first())
        .cloned()?;
    sitzung.letzte_karte = Some(wahl.0.id);
    Some(wahl)
}

/// Ergebnis der Kartenauswahl eines Blocks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auswahlergebnis {
    /// Keine Karte des Blocks gewählt: „Mindestens eine Karte auswaehlen.“
    KeineKarte,
    /// Alle Karten gewählt: Eine vollständige Auswahl ist keine Auswahl.
    Aufgehoben,
    Gespeichert {
        gewaehlt: usize,
        von: usize,
    },
}

/// Setzt die temporäre Auswahl eines Blocks; nur Karten des Blocks zählen.
pub fn auswahl_setzen(
    sitzung: &mut Lernsitzung,
    block: LernblockId,
    karten_des_blocks: &[Karte],
    gewaehlt: &[KarteId],
) -> Auswahlergebnis {
    let im_block: BTreeSet<KarteId> = karten_des_blocks.iter().map(|k| k.id).collect();
    let auswahl: BTreeSet<KarteId> = gewaehlt
        .iter()
        .copied()
        .filter(|id| im_block.contains(id))
        .collect();
    if auswahl.is_empty() {
        return Auswahlergebnis::KeineKarte;
    }
    if auswahl.len() == karten_des_blocks.len() {
        sitzung.kartenauswahl.remove(&block);
        return Auswahlergebnis::Aufgehoben;
    }
    let anzahl = auswahl.len();
    sitzung.kartenauswahl.insert(block, auswahl);
    Auswahlergebnis::Gespeichert {
        gewaehlt: anzahl,
        von: karten_des_blocks.len(),
    }
}
