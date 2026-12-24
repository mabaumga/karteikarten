//! Übungssets („Tests“): frei zusammengestellte Kartenmengen eines Kontos. Ein Test gehört genau
//! einer Person; fremde sind unsichtbar (404), nicht verboten, auch für Mitarbeiter.

use crate::abfrage;
use crate::id::{BenutzerId, KarteId, LernblockId, TestId};
use crate::lernmodus::Lernmodus;
use crate::lernstoff::{EingeordneterBlock, Karte};
use crate::ports::{Benennung, Bestaende, Ergebnis, Test, Umwelt};
use crate::statistik::Auswertung;

use super::auswertung::kartenmenge_auswerten;
use super::lernen::{test_bidirektional, test_karten};
use super::mit_staenden;

/// Grenze, mit der Django die fälligen Karten eines Tests zählt (`limit=999`).
const GRENZE_ZAEHLEN: usize = 999;

/// Ein Test in der Liste.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Testeintrag {
    pub test: Test,
    pub anzahl: usize,
    pub faellig: usize,
}

async fn faellige_zaehlen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    karten: Vec<Karte>,
) -> Ergebnis<usize> {
    let paare = mit_staenden(b, u, benutzer, karten).await?;
    Ok(abfrage::faellige(u, paare, u.heute(), GRENZE_ZAEHLEN).len())
}

/// Alle Tests des Kontos mit Kartenzahl und fälligen Karten (`test_liste`).
pub async fn testliste<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
) -> Ergebnis<Vec<Testeintrag>> {
    let mut liste = Vec::new();
    for test in b.tests(benutzer).await? {
        let karten = b.karten(&test.karten).await?;
        let anzahl = karten.len();
        let faellig = faellige_zaehlen(b, u, benutzer, karten).await?;
        liste.push(Testeintrag {
            test,
            anzahl,
            faellig,
        });
    }
    Ok(liste)
}

/// Ergebnis von Anlegen und Ändern.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Testpflege {
    Gespeichert(TestId),
    /// „Der Test braucht einen Namen.“
    OhneNamen,
    /// „„<name>“ gibt es schon.“
    NameVergeben(String),
}

fn benennung(name: &str, b: Benennung) -> Testpflege {
    match b {
        Benennung::Gespeichert(id) => Testpflege::Gespeichert(id),
        Benennung::NameVergeben => Testpflege::NameVergeben(name.to_string()),
    }
}

/// Neuen Test anlegen (`test_create`); Name und Beschreibung werden getrimmt.
pub async fn test_anlegen<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    name: &str,
    beschreibung: &str,
) -> Ergebnis<Testpflege> {
    let name = name.trim();
    if name.is_empty() {
        return Ok(Testpflege::OhneNamen);
    }
    let r = b.test_anlegen(benutzer, name, beschreibung.trim()).await?;
    Ok(benennung(name, r))
}

/// Namen und Beschreibung ändern (`test_edit`); `None` für fremde Tests.
pub async fn test_aendern<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    id: TestId,
    name: &str,
    beschreibung: &str,
) -> Ergebnis<Option<Testpflege>> {
    if b.test(benutzer, id).await?.is_none() {
        return Ok(None);
    }
    let name = name.trim();
    if name.is_empty() {
        return Ok(Some(Testpflege::OhneNamen));
    }
    let r = b
        .test_aendern(benutzer, id, name, beschreibung.trim())
        .await?;
    Ok(Some(benennung(name, r)))
}

/// Einen eigenen Test löschen; die Karten bleiben. Rückgabe: der Name des gelöschten Tests.
pub async fn test_loeschen<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    id: TestId,
) -> Ergebnis<Option<String>> {
    let Some(test) = b.test(benutzer, id).await? else {
        return Ok(None);
    };
    b.test_loeschen(benutzer, id).await?;
    Ok(Some(test.name))
}

/// Die Karten eines Tests aus einem Herkunftsblock.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Herkunftsgruppe {
    pub block: EingeordneterBlock,
    pub karten: Vec<Karte>,
}

/// Die Seite eines Tests (`test_detail`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Testseite {
    pub test: Test,
    pub gruppen: Vec<Herkunftsgruppe>,
    pub anzahl: usize,
    pub faellig: usize,
    pub modus: Lernmodus,
}

/// Der Modus, mit dem ein Test startet (`_bevorzugter_modus_fuer_test`).
async fn testmodus<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    karten: &[Karte],
) -> Ergebnis<Lernmodus> {
    let bidirektional = test_bidirektional(b, karten).await?;
    let modus = b.benutzerstatistik(benutzer).await?.modus();
    Ok(modus.oder_klassisch(bidirektional, karten.len()))
}

/// Ein Test mit seinen Karten, nach Herkunft gruppiert.
pub async fn testseite<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    id: TestId,
) -> Ergebnis<Option<Testseite>> {
    let Some(test) = b.test(benutzer, id).await? else {
        return Ok(None);
    };
    let karten = test_karten(b, &test).await?;
    let mut gruppen: Vec<Herkunftsgruppe> = Vec::new();
    for karte in &karten {
        // Gruppiert je Block in der Reihenfolge des ersten Auftretens (wie das dict in Django),
        // auch wenn zwei Blöcke gleich heißen und sich ihre Karten in der Sortierung mischen.
        match gruppen
            .iter_mut()
            .find(|g| g.block.block.id == karte.lernblock)
        {
            Some(g) => g.karten.push(karte.clone()),
            None => {
                if let Some(block) = b.lernblock(karte.lernblock).await? {
                    gruppen.push(Herkunftsgruppe {
                        block,
                        karten: vec![karte.clone()],
                    });
                }
            }
        }
    }
    let modus = testmodus(b, benutzer, &karten).await?;
    let anzahl = karten.len();
    let faellig = faellige_zaehlen(b, u, benutzer, karten).await?;
    Ok(Some(Testseite {
        test,
        gruppen,
        anzahl,
        faellig,
        modus,
    }))
}

/// Der Startmodus eines eigenen Tests (`test_lernen`).
pub async fn test_startmodus<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    id: TestId,
) -> Ergebnis<Option<Lernmodus>> {
    let Some(test) = b.test(benutzer, id).await? else {
        return Ok(None);
    };
    let karten = test_karten(b, &test).await?;
    Ok(Some(testmodus(b, benutzer, &karten).await?))
}

/// Wohin Karten übernommen werden.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ziel {
    /// Ein neuer Test mit diesem Namen (`test=neu`, `neuer_name`); gibt es ihn schon, wird er
    /// benutzt.
    Neu(String),
    /// Ein vorhandener Test (`test=<nummer>`).
    Vorhanden(TestId),
    /// Etwas anderes als eine Nummer: 404.
    Ungueltig,
}

/// Ergebnis der Übernahme.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Uebernahme {
    /// Kein Block, ungültiges Ziel oder fremder Test.
    NichtGefunden,
    /// „Keine Karten ausgewählt.“
    KeineKarten,
    /// „Der neue Test braucht einen Namen.“
    OhneNamen,
    Uebernommen {
        test: TestId,
        name: String,
        dazu: usize,
    },
}

/// Karten eines Blocks in einen Test übernehmen (`test_karten_uebernehmen`). Nur Karten des
/// Blocks zählen; schon enthaltene bleiben einmal drin.
pub async fn karten_uebernehmen<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    block: LernblockId,
    karten: &[KarteId],
    ziel: Ziel,
) -> Ergebnis<Uebernahme> {
    if b.lernblock(block).await?.is_none() {
        return Ok(Uebernahme::NichtGefunden);
    }
    let im_block: Vec<KarteId> = b
        .karten_des_blocks(block)
        .await?
        .iter()
        .map(|k| k.id)
        .filter(|id| karten.contains(id))
        .collect();
    if im_block.is_empty() {
        return Ok(Uebernahme::KeineKarten);
    }
    let test_id = match ziel {
        Ziel::Neu(name) => {
            let name = name.trim();
            if name.is_empty() {
                return Ok(Uebernahme::OhneNamen);
            }
            b.test_mit_namen(benutzer, name).await?
        }
        Ziel::Vorhanden(id) => id,
        Ziel::Ungueltig => return Ok(Uebernahme::NichtGefunden),
    };
    let Some(test) = b.test(benutzer, test_id).await? else {
        return Ok(Uebernahme::NichtGefunden);
    };
    let dazu = b.karten_aufnehmen(benutzer, test.id, &im_block).await?;
    Ok(Uebernahme::Uebernommen {
        test: test.id,
        name: test.name,
        dazu,
    })
}

/// Eine Karte aus einem eigenen Test nehmen; die Karte bleibt. `None`, wenn Test oder Karte
/// fehlen (`test_karte_entfernen`).
pub async fn karte_herausnehmen<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    id: TestId,
    karte: KarteId,
) -> Ergebnis<Option<()>> {
    if b.test(benutzer, id).await?.is_none() || b.karte(karte).await?.is_none() {
        return Ok(None);
    }
    b.karte_herausnehmen(benutzer, id, karte).await?;
    Ok(Some(()))
}

/// Fortschritt eines Tests, ohne Tagesverlauf (`test_fortschritt`).
pub async fn testfortschritt<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    id: TestId,
) -> Ergebnis<Option<(Test, Auswertung)>> {
    let Some(test) = b.test(benutzer, id).await? else {
        return Ok(None);
    };
    let karten = test_karten(b, &test).await?;
    let auswertung = kartenmenge_auswerten(b, u, benutzer, &karten, None).await?;
    Ok(Some((test, auswertung)))
}
