//! Lernen: Abfrage eines Blocks, mehrerer Blöcke und eines Tests, Antworten verbuchen,
//! Zurücksetzen, Kartenauswahl, Modus wählen. Jeder Angemeldete darf jeden Lernblock ansehen und
//! üben (Entscheidung 4 vom 24.12.2026); Eigentum gibt es nur am Lernstand und an Tests.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::abfrage::{
    self, Auswahlergebnis, Fortschritt, GRENZE_BLOCK, GRENZE_MEHRERE, Lernsitzung,
};
use crate::antwortpruefung::{self, Ergebnis as Pruefergebnis};
use crate::id::{BenutzerId, KarteId, LernblockId, TestId};
use crate::leitner::{Kartenstand, Stufe};
use crate::lernmodus::Lernmodus;
use crate::lernstoff::{EingeordneterBlock, Karte, Lernblock};
use crate::ports::{Antwortbuchung, Bestaende, Ergebnis, Lernergebnis, Test, Umwelt};
use crate::statistik::{self, quote, serie_nach_lernen};

use super::mit_staenden;

/// Wie viel eines Blocks sicher sitzt (Stufe 5), die kleine Zeile während der Abfrage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kurzfortschritt {
    pub lernblock: LernblockId,
    pub sitzt: usize,
    pub anzahl: usize,
    pub prozent: i64,
}

/// Eine Antwortmöglichkeit im Multiple Choice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Antwortmoeglichkeit {
    pub text: String,
    pub korrekt: bool,
    pub karte: KarteId,
}

/// Die gezeigte Karte einer Abfrage mit allem, was die Seite braucht.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Abfragekarte {
    pub karte: Karte,
    pub stand: Kartenstand,
    /// Der Block, aus dem die Karte stammt (Feldbezeichnungen, Kurzfortschritt).
    pub herkunft: Lernblock,
    pub modus: Lernmodus,
    pub verbleibend: usize,
    pub fortschritt: Fortschritt,
    pub blockfortschritt: Kurzfortschritt,
    /// Nur im Multiple Choice: richtige Antwort und bis zu drei Ablenker, gemischt.
    pub optionen: Vec<Antwortmoeglichkeit>,
    /// Nur im Tippmodus: rückwärts tippen (Begriff zur Definition).
    pub rueckwaerts: bool,
    /// Nur im Tippmodus: die gefragte Seite und die Bezeichnung der einzutippenden.
    pub frage: String,
    pub gefragt_label: String,
}

/// Was eine Abfrage ergibt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Abfrage {
    Karte(Box<Abfragekarte>),
    /// Nichts mehr fällig.
    Fertig,
    /// Multiple Choice braucht mindestens vier Karten.
    ZuWenigKarten,
    /// Rückwärts nur im beidseitigen Block: zurück zur Blockseite.
    NurBeidseitig,
}

/// Kurzfortschritt eines Blocks (`kurzfortschritt`).
pub async fn kurzfortschritt<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    block: LernblockId,
) -> Ergebnis<Kurzfortschritt> {
    let karten = b.karten_des_blocks(block).await?;
    let ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
    let sitzt = b
        .kartenstaende(benutzer, &ids)
        .await?
        .iter()
        .filter(|s| s.stufe == Stufe::HOECHSTE)
        .count();
    Ok(Kurzfortschritt {
        lernblock: block,
        sitzt,
        anzahl: karten.len(),
        prozent: quote(sitzt, karten.len()),
    })
}

fn mc_optionen<U: Umwelt>(u: &U, karte: &Karte, alle: &[Karte]) -> Vec<Antwortmoeglichkeit> {
    let andere: Vec<&Karte> = alle.iter().filter(|k| k.id != karte.id).collect();
    let mut optionen = vec![Antwortmoeglichkeit {
        text: karte.definition.clone(),
        korrekt: true,
        karte: karte.id,
    }];
    optionen.extend(
        abfrage::stichprobe(u, &andere, 3)
            .into_iter()
            .map(|k| Antwortmoeglichkeit {
                text: k.definition.clone(),
                korrekt: false,
                karte: k.id,
            }),
    );
    abfrage::mischen(u, &mut optionen);
    optionen
}

/// Was eine Abfrage von ihrer Quelle (Block, Blöcke, Test) mitbekommt.
struct Rahmen<'a> {
    /// Die Karten, die abgefragt werden dürfen (bei einem Block nach der Kartenauswahl).
    kandidaten: Vec<Karte>,
    /// Alle Karten der Quelle, aus denen Multiple Choice die Ablenker zieht.
    alle: &'a [Karte],
    grenze: usize,
    modus: Lernmodus,
    leisten_schluessel: String,
    tippen_rueckwaerts: bool,
}

/// Gemeinsamer Schluss jeder Abfrage: fällige wählen, nächste Karte, Leiste, Zusätze je Modus.
async fn karte_zeigen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    sitzung: &mut Lernsitzung,
    rahmen: Rahmen<'_>,
) -> Ergebnis<Abfrage> {
    let Rahmen {
        kandidaten,
        alle,
        grenze,
        modus,
        leisten_schluessel,
        tippen_rueckwaerts,
    } = rahmen;
    let paare = mit_staenden(b, u, benutzer, kandidaten).await?;
    let faellige = abfrage::faellige(u, paare, u.heute(), grenze);
    let Some((karte, stand)) = abfrage::naechste_karte(sitzung, &faellige) else {
        return Ok(Abfrage::Fertig);
    };
    let fortschritt = abfrage::sitzungsfortschritt(sitzung, &leisten_schluessel, faellige.len());
    let Some(herkunft) = b.lernblock(karte.lernblock).await? else {
        return Err(crate::ports::Fehler(format!(
            "Karte {} ohne Lernblock {}",
            karte.id, karte.lernblock
        )));
    };
    let herkunft = herkunft.block;
    let blockfortschritt = kurzfortschritt(b, benutzer, herkunft.id).await?;
    let optionen = if modus == Lernmodus::MultipleChoice {
        mc_optionen(u, &karte, alle)
    } else {
        Vec::new()
    };
    let (frage, gefragt_label) = if tippen_rueckwaerts {
        (
            karte.definition.clone(),
            herkunft.vorderseite_label().to_string(),
        )
    } else {
        (
            karte.begriff.clone(),
            herkunft.rueckseite_label().to_string(),
        )
    };
    Ok(Abfrage::Karte(Box::new(Abfragekarte {
        karte,
        stand,
        herkunft,
        modus,
        verbleibend: faellige.len(),
        fortschritt,
        blockfortschritt,
        optionen,
        rueckwaerts: tippen_rueckwaerts,
        frage,
        gefragt_label,
    })))
}

/// Eine Blockabfrage: der Block und was die Abfrage ergibt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockabfrage {
    pub block: EingeordneterBlock,
    /// Alle Karten des Blocks (`lernblock.anzahl_karten`), 0 bei `NurBeidseitig`.
    pub anzahl_karten: usize,
    pub abfrage: Abfrage,
}

/// Abfrage eines Blocks im Modus (`lernen_klassisch`, `…_rueckwaerts`, `…_multiple_choice`,
/// `lernen_tippen`). `tippen_rueckwaerts` gilt nur im Tippmodus und nur im beidseitigen Block.
/// Die Kartenauswahl der Sitzung greift, bevor Stände angelegt werden.
pub async fn block_abfragen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    block_id: LernblockId,
    modus: Lernmodus,
    tippen_rueckwaerts: bool,
    sitzung: &mut Lernsitzung,
) -> Ergebnis<Option<Blockabfrage>> {
    let Some(block) = b.lernblock(block_id).await? else {
        return Ok(None);
    };
    let bidirektional = block.block.bidirektional;
    if modus == Lernmodus::Rueckwaerts && !bidirektional {
        return Ok(Some(Blockabfrage {
            block,
            anzahl_karten: 0,
            abfrage: Abfrage::NurBeidseitig,
        }));
    }
    let alle = b.karten_des_blocks(block_id).await?;
    if modus == Lernmodus::MultipleChoice && alle.len() < Lernmodus::MultipleChoice.mindestkarten()
    {
        return Ok(Some(Blockabfrage {
            block,
            anzahl_karten: alle.len(),
            abfrage: Abfrage::ZuWenigKarten,
        }));
    }
    let auswahl = sitzung.auswahl(block_id).cloned();
    let kandidaten: Vec<Karte> = alle
        .iter()
        .filter(|k| auswahl.as_ref().is_none_or(|a| a.contains(&k.id)))
        .cloned()
        .collect();
    let endung = match modus {
        Lernmodus::Klassisch => "klassisch",
        Lernmodus::Rueckwaerts => "rueckwaerts",
        Lernmodus::MultipleChoice => "mc",
        Lernmodus::Tippen => "tippen",
    };
    let rueckwaerts = modus == Lernmodus::Tippen && tippen_rueckwaerts && bidirektional;
    let rahmen = Rahmen {
        kandidaten,
        alle: &alle,
        grenze: GRENZE_BLOCK,
        modus,
        leisten_schluessel: format!("block-{block_id}-{endung}"),
        tippen_rueckwaerts: rueckwaerts,
    };
    let abfrage = karte_zeigen(b, u, benutzer, sitzung, rahmen).await?;
    Ok(Some(Blockabfrage {
        block,
        anzahl_karten: alle.len(),
        abfrage,
    }))
}

/// Die per `?bloecke=` genannten Blöcke, die das Konto gewählt hat, nach Name sortiert
/// (`_kombinierte_bloecke`). Fremde und ungewählte fallen still heraus.
pub async fn kombinierte_bloecke<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    genannt: &[LernblockId],
) -> Ergebnis<Vec<EingeordneterBlock>> {
    let gewaehlt: BTreeSet<LernblockId> =
        b.gewaehlte_bloecke(benutzer).await?.into_iter().collect();
    let genannt: BTreeSet<LernblockId> = genannt.iter().copied().collect();
    Ok(b.lernbloecke()
        .await?
        .into_iter()
        .filter(|e| genannt.contains(&e.block.id) && gewaehlt.contains(&e.block.id))
        .collect())
}

/// Abfrage über mehrere Blöcke.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kombiniert {
    /// Kein gültiger Block: zurück zur Blockauswahl.
    KeineBloecke,
    Abfrage {
        bloecke: Vec<EingeordneterBlock>,
        /// Die Nummern der Blöcke, mit Komma, für Links und Leiste.
        block_ids: String,
        abfrage: Abfrage,
    },
}

/// Abfrage mehrerer Blöcke (`lernen_kombiniert`, `…_mc`, `…_tippen`); rückwärts gibt es dort
/// nicht, der Aufrufer übergibt dann „klassisch“.
pub async fn kombiniert_abfragen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    genannt: &[LernblockId],
    modus: Lernmodus,
    sitzung: &mut Lernsitzung,
) -> Ergebnis<Kombiniert> {
    let bloecke = kombinierte_bloecke(b, benutzer, genannt).await?;
    if bloecke.is_empty() {
        return Ok(Kombiniert::KeineBloecke);
    }
    let block_ids = bloecke
        .iter()
        .map(|e| e.block.id.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let mut alle = Vec::new();
    for e in &bloecke {
        alle.extend(b.karten_des_blocks(e.block.id).await?);
    }
    let modus = modus.kombiniert();
    if modus == Lernmodus::MultipleChoice && alle.len() < Lernmodus::MultipleChoice.mindestkarten()
    {
        return Ok(Kombiniert::Abfrage {
            bloecke,
            block_ids,
            abfrage: Abfrage::ZuWenigKarten,
        });
    }
    let endung = match modus {
        Lernmodus::MultipleChoice => "mc",
        Lernmodus::Tippen => "tippen",
        Lernmodus::Klassisch | Lernmodus::Rueckwaerts => "klassisch",
    };
    let rahmen = Rahmen {
        kandidaten: alle.clone(),
        alle: &alle,
        grenze: GRENZE_MEHRERE,
        modus,
        leisten_schluessel: format!("kombiniert-{block_ids}-{endung}"),
        tippen_rueckwaerts: false,
    };
    let abfrage = karte_zeigen(b, u, benutzer, sitzung, rahmen).await?;
    Ok(Kombiniert::Abfrage {
        bloecke,
        block_ids,
        abfrage,
    })
}

/// Die Karten eines Tests, nach Name des Herkunftsblocks und Begriff (`_test_karten`).
pub async fn test_karten<B: Bestaende>(b: &B, test: &Test) -> Ergebnis<Vec<Karte>> {
    let mut karten = b.karten(&test.karten).await?;
    let mut namen: HashMap<LernblockId, String> = HashMap::new();
    for k in &karten {
        if !namen.contains_key(&k.lernblock)
            && let Some(e) = b.lernblock(k.lernblock).await?
        {
            namen.insert(k.lernblock, e.block.name);
        }
    }
    karten.sort_by(|a, c| {
        let na = namen.get(&a.lernblock).map(String::as_str).unwrap_or("");
        let nc = namen.get(&c.lernblock).map(String::as_str).unwrap_or("");
        na.cmp(nc).then_with(|| a.begriff.cmp(&c.begriff))
    });
    Ok(karten)
}

/// Rückwärts nur, wenn jede Karte aus einem beidseitigen Block stammt und es Karten gibt
/// (`Test.bidirektional`).
pub async fn test_bidirektional<B: Bestaende>(b: &B, karten: &[Karte]) -> Ergebnis<bool> {
    if karten.is_empty() {
        return Ok(false);
    }
    let bloecke: BTreeSet<LernblockId> = karten.iter().map(|k| k.lernblock).collect();
    for id in bloecke {
        match b.lernblock(id).await? {
            Some(e) if e.block.bidirektional => {}
            _ => return Ok(false),
        }
    }
    Ok(true)
}

/// Abfrage eines Tests.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Testabfrage {
    /// Unbekannter Modus in der Adresse: zurück zum Start des Tests.
    UnbekannterModus,
    /// Rückwärts, aber nicht jede Karte ist beidseitig: weiter mit „klassisch“.
    NurKlassisch,
    Abfrage {
        test: Test,
        abfrage: Abfrage,
    },
}

/// Abfrage eines eigenen Tests (`test_lernen_modus`); fremde Tests sind unsichtbar.
pub async fn test_abfragen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    test_id: TestId,
    modus_schluessel: &str,
    sitzung: &mut Lernsitzung,
) -> Ergebnis<Option<Testabfrage>> {
    let Some(test) = b.test(benutzer, test_id).await? else {
        return Ok(None);
    };
    let Some(modus) = Lernmodus::aus_schluessel(modus_schluessel) else {
        return Ok(Some(Testabfrage::UnbekannterModus));
    };
    let alle = test_karten(b, &test).await?;
    if modus == Lernmodus::Rueckwaerts && !test_bidirektional(b, &alle).await? {
        return Ok(Some(Testabfrage::NurKlassisch));
    }
    if modus == Lernmodus::MultipleChoice && alle.len() < Lernmodus::MultipleChoice.mindestkarten()
    {
        return Ok(Some(Testabfrage::Abfrage {
            test,
            abfrage: Abfrage::ZuWenigKarten,
        }));
    }
    let rahmen = Rahmen {
        kandidaten: alle.clone(),
        alle: &alle,
        grenze: GRENZE_MEHRERE,
        modus,
        leisten_schluessel: format!("test-{test_id}-{}", modus.schluessel()),
        tippen_rueckwaerts: false,
    };
    let abfrage = karte_zeigen(b, u, benutzer, sitzung, rahmen).await?;
    Ok(Some(Testabfrage::Abfrage { test, abfrage }))
}

/// Eine Antwort verbuchen (`_antwort_verbuchen`): Leitner-Stufe weiter oder zurück, Lernergebnis
/// mit dem Modus der Anfrage, Tages- und Gesamtstatistik, Serie bei richtiger Antwort.
pub async fn antwort_verbuchen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    karte_id: KarteId,
    richtig: bool,
    modus: &str,
) -> Ergebnis<Option<Kartenstand>> {
    let Some(karte) = b.karte(karte_id).await? else {
        return Ok(None);
    };
    let heute = u.heute();
    let alt = b
        .kartenstaende_sichern(benutzer, &[karte.id], heute)
        .await?
        .into_iter()
        .next()
        .unwrap_or_else(|| Kartenstand::neu(benutzer, karte.id, heute));
    let stand = alt.nach_antwort(richtig, heute);
    let statistik = b.benutzerstatistik(benutzer).await?;
    let serie =
        richtig.then(|| serie_nach_lernen(statistik.letzter_lerntag, statistik.streak, heute));
    b.antwort_buchen(&Antwortbuchung {
        benutzer,
        lernblock: karte.lernblock,
        stand: stand.clone(),
        ergebnis: Lernergebnis {
            karte: karte.id,
            modus: modus.to_string(),
            richtig,
            zeitstempel: u.jetzt(),
        },
        heute,
        serie,
    })
    .await?;
    Ok(Some(stand))
}

/// Ergebnis einer eingetippten Antwort.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tippergebnis {
    pub ergebnis: Pruefergebnis,
    pub richtig: bool,
    pub loesung: String,
    pub stand: Kartenstand,
}

/// Eingetippte Antwort prüfen und verbuchen (`karte_tippen_antwort`). Rückwärts ist der Begriff
/// die Lösung, gleich ob der Block beidseitig ist (wie Django).
pub async fn tipp_antwort<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    karte_id: KarteId,
    eingabe: &str,
    rueckwaerts: bool,
) -> Ergebnis<Option<Tippergebnis>> {
    let Some(karte) = b.karte(karte_id).await? else {
        return Ok(None);
    };
    let loesung = if rueckwaerts {
        karte.begriff.clone()
    } else {
        karte.definition.clone()
    };
    let ergebnis = antwortpruefung::pruefe_antwort(eingabe, &loesung);
    let richtig = ergebnis.zaehlt_als_richtig();
    let Some(stand) = antwort_verbuchen(b, u, benutzer, karte_id, richtig, "tippen").await? else {
        return Ok(None);
    };
    Ok(Some(Tippergebnis {
        ergebnis,
        richtig,
        loesung,
        stand,
    }))
}

async fn auf_heute_stellen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    karten: &[KarteId],
) -> Ergebnis<()> {
    let heute = u.heute();
    let staende: Vec<Kartenstand> = b
        .kartenstaende_sichern(benutzer, karten, heute)
        .await?
        .iter()
        .map(|s| s.zurueckgesetzt(heute))
        .collect();
    b.kartenstaende_speichern(&staende).await
}

/// Alle Karten eines Blocks auf heute fällig stellen, bei aktiver Auswahl nur die gewählten
/// (`karten_zuruecksetzen`). Die Stufe bleibt.
pub async fn block_zuruecksetzen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    block: LernblockId,
    sitzung: &Lernsitzung,
) -> Ergebnis<Option<()>> {
    if b.lernblock(block).await?.is_none() {
        return Ok(None);
    }
    let auswahl = sitzung.auswahl(block);
    let karten: Vec<KarteId> = b
        .karten_des_blocks(block)
        .await?
        .iter()
        .map(|k| k.id)
        .filter(|id| auswahl.is_none_or(|a| a.contains(id)))
        .collect();
    auf_heute_stellen(b, u, benutzer, &karten).await?;
    Ok(Some(()))
}

/// Die Karten der genannten, vom Konto gewählten Blöcke auf heute fällig stellen
/// (`karten_zuruecksetzen_kombiniert`); fremde Blöcke bleiben unberührt.
pub async fn kombiniert_zuruecksetzen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    genannt: &[LernblockId],
) -> Ergebnis<()> {
    let mut karten = Vec::new();
    for e in kombinierte_bloecke(b, benutzer, genannt).await? {
        karten.extend(b.karten_des_blocks(e.block.id).await?.iter().map(|k| k.id));
    }
    auf_heute_stellen(b, u, benutzer, &karten).await
}

/// Alle Karten eines eigenen Tests auf heute fällig stellen (`test_zuruecksetzen`).
pub async fn test_zuruecksetzen<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    test: TestId,
) -> Ergebnis<Option<()>> {
    let Some(test) = b.test(benutzer, test).await? else {
        return Ok(None);
    };
    let karten: Vec<KarteId> = b.karten(&test.karten).await?.iter().map(|k| k.id).collect();
    auf_heute_stellen(b, u, benutzer, &karten).await?;
    Ok(Some(()))
}

/// Der Modus, mit dem „Lernen“ an einem Block startet (`lernen_starten`).
pub async fn startmodus<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    block: LernblockId,
) -> Ergebnis<Option<Lernmodus>> {
    let Some(e) = b.lernblock(block).await? else {
        return Ok(None);
    };
    let anzahl = b.karten_des_blocks(block).await?.len();
    let modus = b.benutzerstatistik(benutzer).await?.modus();
    Ok(Some(modus.oder_klassisch(e.block.bidirektional, anzahl)))
}

/// Ein Modus in der Auswahl (`_modi_fuer_block`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Moduswahl {
    pub modus: Lernmodus,
    pub moeglich: bool,
    pub gewaehlt: bool,
}

/// Die vier Modi für einen Block (`modus_waehlen`, GET).
pub async fn modusauswahl<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    block: LernblockId,
) -> Ergebnis<Option<(EingeordneterBlock, Vec<Moduswahl>)>> {
    let Some(e) = b.lernblock(block).await? else {
        return Ok(None);
    };
    let anzahl = b.karten_des_blocks(block).await?.len();
    let gespeichert = b.benutzerstatistik(benutzer).await?.bevorzugter_modus;
    let modi = Lernmodus::ALLE
        .into_iter()
        .map(|m| Moduswahl {
            modus: m,
            moeglich: m.moeglich(e.block.bidirektional, anzahl),
            gewaehlt: m.schluessel() == gespeichert,
        })
        .collect();
    Ok(Some((e, modi)))
}

/// Den bevorzugten Modus am Konto speichern (`modus_waehlen`, POST); ein unbekannter Modus wird
/// ignoriert. `None`, wenn es den Block nicht gibt.
pub async fn modus_waehlen<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
    block: LernblockId,
    schluessel: &str,
) -> Ergebnis<Option<()>> {
    if b.lernblock(block).await?.is_none() {
        return Ok(None);
    }
    if let Some(modus) = Lernmodus::aus_schluessel(schluessel) {
        b.bevorzugten_modus_setzen(benutzer, modus).await?;
    }
    Ok(Some(()))
}

/// Alle gewählten Blöcke zusammen im bevorzugten Modus (`lernen_alles`); `None` ohne Auswahl.
pub async fn alles_lernen<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
) -> Ergebnis<Option<(Lernmodus, Vec<LernblockId>)>> {
    let bloecke = b.gewaehlte_bloecke(benutzer).await?;
    if bloecke.is_empty() {
        return Ok(None);
    }
    let modus = b.benutzerstatistik(benutzer).await?.modus().kombiniert();
    Ok(Some((modus, bloecke)))
}

/// Die Seite eines Blocks (`lernblock_detail`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blockseite {
    pub block: EingeordneterBlock,
    pub anzahl_karten: usize,
    pub faellig_gesamt: usize,
    pub faellig_auswahl: usize,
    pub ring_versatz: i64,
    pub zuletzt_gelernt: Option<crate::ports::Zeitpunkt>,
    pub modus: Lernmodus,
    pub hat_block: bool,
    pub auswahl_anzahl: Option<usize>,
}

/// Die Blockseite; legt für jede Karte den Stand an (wie Django).
pub async fn blockseite<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    block_id: LernblockId,
    sitzung: &Lernsitzung,
) -> Ergebnis<Option<Blockseite>> {
    let Some(block) = b.lernblock(block_id).await? else {
        return Ok(None);
    };
    let hat_block = b.gewaehlte_bloecke(benutzer).await?.contains(&block_id);
    let karten = b.karten_des_blocks(block_id).await?;
    let anzahl_karten = karten.len();
    let ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
    let heute = u.heute();
    let auswahl = sitzung.auswahl(block_id);
    let mut faellig_gesamt = 0;
    let mut faellig_auswahl = 0;
    for stand in b.kartenstaende_sichern(benutzer, &ids, heute).await? {
        if stand.ist_faellig(heute) {
            faellig_gesamt += 1;
            if auswahl.is_none_or(|a| a.contains(&stand.karte)) {
                faellig_auswahl += 1;
            }
        }
    }
    let zuletzt_gelernt = b
        .lernergebnisse(benutzer, &ids)
        .await?
        .iter()
        .map(|e| e.zeitstempel)
        .max();
    let anteil = quote(faellig_auswahl, anzahl_karten);
    let modus = b
        .benutzerstatistik(benutzer)
        .await?
        .modus()
        .oder_klassisch(block.block.bidirektional, anzahl_karten);
    Ok(Some(Blockseite {
        block,
        anzahl_karten,
        faellig_gesamt,
        faellig_auswahl,
        ring_versatz: statistik::ring_versatz(anteil),
        zuletzt_gelernt,
        modus,
        hat_block,
        auswahl_anzahl: auswahl.map(BTreeSet::len),
    }))
}

/// Eine Karte in der Kartenauswahl.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auswahlkarte {
    pub karte: Karte,
    pub stand: Kartenstand,
    pub gewaehlt: bool,
    pub falsch: usize,
}

/// Die Karten einer Stufe in der Kartenauswahl, meiste Fehler zuerst.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auswahlgruppe {
    pub stufe: Stufe,
    pub karten: Vec<Auswahlkarte>,
    pub gewaehlt: usize,
}

/// Die Seite der Kartenauswahl (`kartenauswahl`, GET).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kartenauswahl {
    pub block: EingeordneterBlock,
    /// Nur Stufen mit Karten.
    pub gruppen: Vec<Auswahlgruppe>,
    pub tests: Vec<Test>,
    pub anzahl_problemkarten: usize,
    pub auswahl_anzahl: Option<usize>,
}

/// Die Kartenauswahl eines Blocks; `nur_problem` (`?nur=problem`) markiert genau die Karten mit
/// falschen Antworten. Legt für jede Karte den Stand an.
pub async fn kartenauswahl<B: Bestaende, U: Umwelt>(
    b: &B,
    u: &U,
    benutzer: BenutzerId,
    block_id: LernblockId,
    nur_problem: bool,
    sitzung: &Lernsitzung,
) -> Ergebnis<Option<Kartenauswahl>> {
    let Some(block) = b.lernblock(block_id).await? else {
        return Ok(None);
    };
    let karten = b.karten_des_blocks(block_id).await?;
    let ids: Vec<KarteId> = karten.iter().map(|k| k.id).collect();
    let mut falsch: HashMap<KarteId, usize> = HashMap::new();
    for e in b.lernergebnisse(benutzer, &ids).await? {
        if !e.richtig {
            *falsch.entry(e.karte).or_insert(0) += 1;
        }
    }
    let auswahl = sitzung.auswahl(block_id);
    let mut gruppen: BTreeMap<Stufe, Vec<Auswahlkarte>> = BTreeMap::new();
    for (karte, stand) in mit_staenden(b, u, benutzer, karten).await? {
        let anzahl_falsch = falsch.get(&karte.id).copied().unwrap_or(0);
        let gewaehlt = if nur_problem {
            anzahl_falsch > 0
        } else {
            auswahl.is_none_or(|a| a.contains(&karte.id))
        };
        gruppen.entry(stand.stufe).or_default().push(Auswahlkarte {
            karte,
            stand,
            gewaehlt,
            falsch: anzahl_falsch,
        });
    }
    let gruppen = gruppen
        .into_iter()
        .map(|(stufe, mut karten)| {
            karten.sort_by_key(|k| std::cmp::Reverse(k.falsch));
            let gewaehlt = karten.iter().filter(|k| k.gewaehlt).count();
            Auswahlgruppe {
                stufe,
                karten,
                gewaehlt,
            }
        })
        .collect();
    Ok(Some(Kartenauswahl {
        block,
        gruppen,
        tests: b.tests(benutzer).await?,
        anzahl_problemkarten: falsch.len(),
        auswahl_anzahl: auswahl.map(BTreeSet::len),
    }))
}

/// Die temporäre Auswahl eines Blocks setzen (`kartenauswahl`, POST).
pub async fn kartenauswahl_setzen<B: Bestaende>(
    b: &B,
    block_id: LernblockId,
    gewaehlt: &[KarteId],
    sitzung: &mut Lernsitzung,
) -> Ergebnis<Option<Auswahlergebnis>> {
    if b.lernblock(block_id).await?.is_none() {
        return Ok(None);
    }
    let karten = b.karten_des_blocks(block_id).await?;
    Ok(Some(abfrage::auswahl_setzen(
        sitzung, block_id, &karten, gewaehlt,
    )))
}

/// Die temporäre Auswahl verwerfen (`kartenauswahl_aufheben`); `Some(true)`, wenn es eine gab.
pub async fn kartenauswahl_aufheben<B: Bestaende>(
    b: &B,
    block_id: LernblockId,
    sitzung: &mut Lernsitzung,
) -> Ergebnis<Option<bool>> {
    if b.lernblock(block_id).await?.is_none() {
        return Ok(None);
    }
    Ok(Some(sitzung.kartenauswahl.remove(&block_id).is_some()))
}

/// Ein gewählter Block auf der Offline-Seite (`lernen_offline`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offlineblock {
    pub id: LernblockId,
    pub name: String,
    pub karten_anzahl: usize,
}

/// Die vom Konto gewählten Blöcke mit Kartenzahl, nach Name (`lernen_offline`, `order_by("name")`).
/// Legt keinen Lernstand an.
pub async fn offline_bloecke<B: Bestaende>(
    b: &B,
    benutzer: BenutzerId,
) -> Ergebnis<Vec<Offlineblock>> {
    let mut liste = Vec::new();
    for id in b.gewaehlte_bloecke(benutzer).await? {
        if let Some(e) = b.lernblock(id).await? {
            liste.push(Offlineblock {
                id,
                name: e.block.name,
                karten_anzahl: b.karten_des_blocks(id).await?.len(),
            });
        }
    }
    liste.sort_by(|a, c| a.name.cmp(&c.name));
    Ok(liste)
}
