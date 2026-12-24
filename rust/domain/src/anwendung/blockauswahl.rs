//! Blockauswahl und Profil: welche Blöcke ein Konto lernt, Name und bevorzugte Jahrgangsstufe.
//! Wählen und Abwählen betrifft nur die Zuordnung, nie den Lernstand.

use std::collections::BTreeSet;

use crate::id::{BenutzerId, EinheitId, JahrgangsstufeId, LehrwerkId, LernblockId, SchulfachId};
use crate::lernstoff::{EingeordneterBlock, Jahrgangsstufe, Schulfach};
use crate::ports::{Benutzer, Benutzerstatistik, Bestaende, Ergebnis};

/// Ein Block in der Auswahl.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auswahleintrag {
    pub block: EingeordneterBlock,
    pub ausgewaehlt: bool,
    /// Karten im Block (`lernblock.anzahl_karten`).
    pub anzahl_karten: usize,
}

/// Ein Kapitel im Baum; `einheit` fehlt für „Ohne Kapitel“.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kapitelknoten {
    pub einheit: Option<EinheitId>,
    pub name: String,
    pub bloecke: Vec<Auswahleintrag>,
    pub anzahl: usize,
    pub gewaehlt: usize,
}

/// Ein Buch im Baum; `lehrwerk` fehlt für „Ohne Buch“.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buchknoten {
    pub lehrwerk: Option<LehrwerkId>,
    pub name: String,
    pub kapitel: Vec<Kapitelknoten>,
    pub anzahl: usize,
    pub gewaehlt: usize,
}

/// Buch → Kapitel → Lernblock (`_blockbaum`): Bücher nach Anzeige, ohne Buch zuletzt; Kapitel
/// nach Reihenfolge und Name, ohne Kapitel zuletzt.
pub fn blockbaum(eintraege: Vec<Auswahleintrag>) -> Vec<Buchknoten> {
    /// Nummer, Reihenfolge und Name einer Einheit, für Gruppe und Sortierung.
    type Kapitel = (Option<(EinheitId, i64, String)>, Vec<Auswahleintrag>);
    struct Buch {
        id: Option<LehrwerkId>,
        name: String,
        kapitel: Vec<Kapitel>,
    }
    let mut buecher: Vec<Buch> = Vec::new();
    for e in eintraege {
        let lw = e.block.einordnung.lehrwerk.as_ref();
        let buch_id = lw.map(|l| l.id);
        let einheit = e
            .block
            .einordnung
            .einheit
            .as_ref()
            .map(|u| (u.id, u.reihenfolge, u.name.clone()));
        let pos = match buecher.iter().position(|b| b.id == buch_id) {
            Some(p) => p,
            None => {
                buecher.push(Buch {
                    id: buch_id,
                    name: lw.map(|l| l.anzeige()).unwrap_or_default(),
                    kapitel: Vec::new(),
                });
                buecher.len() - 1
            }
        };
        let kapitel = &mut buecher[pos].kapitel;
        let schluessel = einheit.as_ref().map(|(id, _, _)| *id);
        match kapitel
            .iter_mut()
            .find(|(k, _)| k.as_ref().map(|(id, _, _)| *id) == schluessel)
        {
            Some((_, liste)) => liste.push(e),
            None => kapitel.push((einheit, vec![e])),
        }
    }
    buecher.sort_by(|a, c| (a.id.is_none(), &a.name).cmp(&(c.id.is_none(), &c.name)));
    buecher
        .into_iter()
        .map(|mut buch| {
            buch.kapitel.sort_by(|(a, _), (c, _)| {
                let sa = (
                    a.is_none(),
                    a.as_ref().map_or(0, |k| k.1),
                    a.as_ref().map(|k| &k.2),
                );
                let sc = (
                    c.is_none(),
                    c.as_ref().map_or(0, |k| k.1),
                    c.as_ref().map(|k| &k.2),
                );
                sa.cmp(&sc)
            });
            let kapitel: Vec<Kapitelknoten> = buch
                .kapitel
                .into_iter()
                .map(|(k, bloecke)| Kapitelknoten {
                    einheit: k.as_ref().map(|(id, _, _)| *id),
                    name: k.map_or_else(|| "Ohne Kapitel".to_string(), |(_, _, n)| n),
                    anzahl: bloecke.len(),
                    gewaehlt: bloecke.iter().filter(|e| e.ausgewaehlt).count(),
                    bloecke,
                })
                .collect();
            Buchknoten {
                name: if buch.id.is_some() {
                    buch.name
                } else {
                    "Ohne Buch".to_string()
                },
                lehrwerk: buch.id,
                anzahl: kapitel.iter().map(|k| k.anzahl).sum(),
                gewaehlt: kapitel.iter().map(|k| k.gewaehlt).sum(),
                kapitel,
            }
        })
        .collect()
}

/// Filter der Blockauswahl, wie ihn die Adresse nennt.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Auswahlfilter {
    /// `?fach=`: das **direkte** Schulfach des Blocks (`schulfach_id`), nicht das angezeigte.
    pub schulfach: Option<SchulfachId>,
    /// `?stufe=`: die direkte Jahrgangsstufe des Blocks.
    pub stufe: Option<JahrgangsstufeId>,
    /// `?ausgewaehlt=1`: nur gewählte Blöcke.
    pub nur_ausgewaehlt: bool,
    /// Die Adresse trägt gar keinen Parameter: Dann gilt die bevorzugte Jahrgangsstufe.
    pub ohne_parameter: bool,
}

/// Die Seite der Blockauswahl (`meine_lernbloecke`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockauswahl {
    pub baum: Vec<Buchknoten>,
    pub schulfaecher: Vec<Schulfach>,
    pub jahrgangsstufen: Vec<Jahrgangsstufe>,
    /// Die wirksame Stufe (aus der Adresse oder dem Profil).
    pub stufe: Option<JahrgangsstufeId>,
    pub anzahl_ausgewaehlt: usize,
    pub anzahl_sichtbar: usize,
}

pub async fn blockauswahl<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    filter: &Auswahlfilter,
) -> Ergebnis<Blockauswahl> {
    let statistik = b.benutzerstatistik(benutzer).await?;
    let stufe = match filter.stufe {
        Some(s) => Some(s),
        None if filter.ohne_parameter => statistik.bevorzugte_jahrgangsstufe,
        None => None,
    };
    let gewaehlt: BTreeSet<LernblockId> =
        b.gewaehlte_bloecke(benutzer).await?.into_iter().collect();
    let mut eintraege: Vec<Auswahleintrag> = Vec::new();
    for e in b.lernbloecke().await? {
        let passt = filter
            .schulfach
            .is_none_or(|f| e.block.schulfach == Some(f))
            && stufe.is_none_or(|s| e.block.jahrgangsstufe == Some(s));
        let ausgewaehlt = gewaehlt.contains(&e.block.id);
        if !passt || (filter.nur_ausgewaehlt && !ausgewaehlt) {
            continue;
        }
        let anzahl_karten = b.karten_des_blocks(e.block.id).await?.len();
        eintraege.push(Auswahleintrag {
            ausgewaehlt,
            anzahl_karten,
            block: e,
        });
    }
    Ok(Blockauswahl {
        anzahl_sichtbar: eintraege.len(),
        baum: blockbaum(eintraege),
        schulfaecher: b.schulfaecher().await?,
        jahrgangsstufen: b.jahrgangsstufen().await?,
        stufe,
        anzahl_ausgewaehlt: gewaehlt.len(),
    })
}

/// Die Auswahl in einem Zug setzen (`lernbloecke_speichern`): Entschieden wird nur über die
/// Blöcke, die auf der Seite standen (`sichtbar`); ein Filter wählt nichts ab, was er ausblendet.
/// Rückgabe: Anzahl der danach gewählten Blöcke.
pub async fn blockwahl_speichern<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    gewaehlt: &[LernblockId],
    sichtbar: &[LernblockId],
) -> Ergebnis<usize> {
    let sichtbar: BTreeSet<LernblockId> = sichtbar.iter().copied().collect();
    let gewaehlt: BTreeSet<LernblockId> = gewaehlt
        .iter()
        .copied()
        .filter(|id| sichtbar.contains(id))
        .collect();
    let vorhanden: BTreeSet<LernblockId> = b
        .gewaehlte_bloecke(benutzer)
        .await?
        .into_iter()
        .filter(|id| sichtbar.contains(id))
        .collect();
    let weg: Vec<LernblockId> = vorhanden.difference(&gewaehlt).copied().collect();
    let dazu: Vec<LernblockId> = gewaehlt.difference(&vorhanden).copied().collect();
    b.blockwahl_aendern(benutzer, &dazu, &weg).await?;
    Ok(b.gewaehlte_bloecke(benutzer).await?.len())
}

/// Die Profilseite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profilseite {
    pub benutzer: Benutzer,
    pub statistik: Benutzerstatistik,
    pub jahrgangsstufen: Vec<Jahrgangsstufe>,
}

pub async fn profilseite<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
) -> Ergebnis<Option<Profilseite>> {
    let Some(konto) = b.benutzer(benutzer).await? else {
        return Ok(None);
    };
    Ok(Some(Profilseite {
        benutzer: konto,
        statistik: b.benutzerstatistik(benutzer).await?,
        jahrgangsstufen: b.jahrgangsstufen().await?,
    }))
}

/// Ergebnis des Speicherns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profilergebnis {
    Gespeichert,
    /// „Diese Jahrgangsstufe gibt es nicht.“ Nichts wird gespeichert.
    UnbekannteStufe,
}

/// Name und bevorzugte Jahrgangsstufe speichern (`profil`, POST). `stufe` ist das Formularfeld:
/// leer löscht die Vorgabe, sonst muss es die Nummer einer vorhandenen Stufe sein.
pub async fn profil_speichern<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    vorname: &str,
    nachname: &str,
    stufe: &str,
) -> Ergebnis<Profilergebnis> {
    let gewaehlt = if stufe.is_empty() {
        None
    } else {
        let stufen = b.jahrgangsstufen().await?;
        match JahrgangsstufeId::aus_text(stufe).filter(|id| stufen.iter().any(|s| s.id == *id)) {
            Some(id) => Some(id),
            None => return Ok(Profilergebnis::UnbekannteStufe),
        }
    };
    b.profil_speichern(benutzer, vorname.trim(), nachname.trim(), gewaehlt)
        .await?;
    Ok(Profilergebnis::Gespeichert)
}
