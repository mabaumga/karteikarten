//! Speicher-Adapter: die Bestands-Ports der Domain im Arbeitsspeicher. Nur für Tests und die
//! Demo; gibt Kopien heraus, nie Verweise. Keine Tests hier (L2-rust-hex „Tests“): Abweichungen
//! fängt ein Fall in `tests/szenarien/vertraege.rs`.
//!
//! Was noch kein Port anlegen kann (Lernstoff, Konten; die Verwaltung folgt in Welle 5), legen die
//! Methoden unter „Vorbereiten“ an. Sortierungen bilden SQLite ohne Collation nach: Texte
//! byteweise wie `String::cmp`, bei Gleichstand nach Nummer.

mod einspielen;
mod kontenpflege;
mod pflege;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Mutex, MutexGuard};

use chrono::NaiveDate;
use karteikarten_domain::id::{
    BenutzerId, EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId, TestId,
};
use karteikarten_domain::leitner::Kartenstand;
use karteikarten_domain::lernmodus::Lernmodus;
use karteikarten_domain::lernstoff::{
    EingeordneterBlock, Einheit, Einordnung, Jahrgangsstufe, Karte, Lehrwerk, Lernblock, Schulfach,
};
use karteikarten_domain::ports::{
    Anmeldekonto, Antwortbuchung, Benennung, Benutzer, Benutzerstatistik, Ergebnis, Fehler, Konten,
    Lernergebnis, Lernstand, Lernstoff, Offline, Offlineblock, Offlinekarte, Sitzungskonto,
    Tagesstatistik, Test, Uebungssets, Zeitpunkt, Zugang,
};

#[derive(Debug, Clone, Default)]
struct Inhalt {
    naechste_nummer: i64,
    schulfaecher: BTreeMap<SchulfachId, Schulfach>,
    jahrgangsstufen: BTreeMap<JahrgangsstufeId, Jahrgangsstufe>,
    lehrwerke: BTreeMap<LehrwerkId, Lehrwerk>,
    einheiten: BTreeMap<EinheitId, Einheit>,
    bloecke: BTreeMap<LernblockId, Lernblock>,
    karten: BTreeMap<KarteId, Karte>,
    benutzer: BTreeMap<BenutzerId, Benutzer>,
    staende: BTreeMap<(BenutzerId, KarteId), Kartenstand>,
    /// Antworten mit Konto, in der Reihenfolge der Anlage (entspricht der Nummer).
    ergebnisse: Vec<(BenutzerId, Lernergebnis)>,
    tage: BTreeMap<(BenutzerId, LernblockId, NaiveDate), Tagesstatistik>,
    statistik: BTreeMap<BenutzerId, Benutzerstatistik>,
    /// Gewählte Blöcke je Konto, in der Reihenfolge der Wahl.
    wahl: BTreeMap<BenutzerId, Vec<LernblockId>>,
    tests: BTreeMap<TestId, Test>,
    /// Kennwort-Hash und `is_active` je Konto.
    kennwoerter: BTreeMap<BenutzerId, (String, bool)>,
    letzte_anmeldung: BTreeMap<BenutzerId, Zeitpunkt>,
    /// Sitzungen je Token-Hash: Konto und Ablauf.
    sitzungen: BTreeMap<String, (BenutzerId, Zeitpunkt)>,
    /// Beschreibung und Thema je Block (nur der Offline-Abgleich liest sie).
    blocktexte: BTreeMap<LernblockId, (String, String)>,
    /// Die Felder der Offline-Nutzung je Karte; fehlt ein Eintrag, gelten Djangos Vorgaben.
    offline: BTreeMap<KarteId, Offlinekarte>,
    /// Sitzungswerte je Token-Hash (JSON-Text).
    sitzungsdaten: BTreeMap<String, String>,
    /// Verlag je Buch und Beschreibung je Kapitel (nur die Verwaltung liest sie).
    verlage: BTreeMap<LehrwerkId, String>,
    kapiteltexte: BTreeMap<EinheitId, String>,
    /// E-Mail-Adresse je Konto (nur die Benutzerverwaltung liest sie).
    emails: BTreeMap<BenutzerId, String>,
    /// Sprachen je Buch und `feld_konfiguration` je Block (JSON-Text, vom Upload).
    sprachen: BTreeMap<LehrwerkId, String>,
    blockfelder: BTreeMap<LernblockId, String>,
    /// Das Importprotokoll (`ImportLog`), in der Reihenfolge der Anlage.
    protokolle: Vec<karteikarten_domain::ports::Protokoll>,
}

impl Inhalt {
    fn nummer(&mut self) -> i64 {
        self.naechste_nummer += 1;
        self.naechste_nummer
    }

    fn einordnen(&self, block: &Lernblock) -> EingeordneterBlock {
        let einheit = block
            .einheit
            .and_then(|id| self.einheiten.get(&id))
            .cloned();
        let lehrwerk = einheit
            .as_ref()
            .and_then(|e| self.lehrwerke.get(&e.lehrwerk))
            .cloned();
        let schulfach =
            karteikarten_domain::lernstoff::angezeigtes_schulfach(block, lehrwerk.as_ref())
                .and_then(|id| self.schulfaecher.get(&id))
                .cloned();
        EingeordneterBlock {
            block: block.clone(),
            einordnung: Einordnung {
                einheit,
                lehrwerk,
                schulfach,
            },
        }
    }

    fn statistik(&mut self, benutzer: BenutzerId) -> &mut Benutzerstatistik {
        self.statistik.entry(benutzer).or_default()
    }

    fn name_frei(&self, benutzer: BenutzerId, name: &str, ausser: Option<TestId>) -> bool {
        !self
            .tests
            .values()
            .any(|t| t.benutzer == benutzer && t.name == name && Some(t.id) != ausser)
    }
}

fn sortiere_karten(karten: &mut [Karte]) {
    karten.sort_by(|a, b| a.begriff.cmp(&b.begriff).then(a.id.cmp(&b.id)));
}

/// Der Bestand im Arbeitsspeicher.
#[derive(Debug, Default)]
pub struct Speicher {
    inhalt: Mutex<Inhalt>,
}

impl Speicher {
    pub fn neu() -> Self {
        Self::default()
    }

    fn sperren(&self) -> Ergebnis<MutexGuard<'_, Inhalt>> {
        self.inhalt
            .lock()
            .map_err(|_| Fehler("Speicher: Sperre vergiftet".into()))
    }

    // --- Vorbereiten (was noch kein Port anlegen kann) -----------------------------------

    pub fn schulfach_anlegen(&self, name: &str) -> Ergebnis<SchulfachId> {
        let mut i = self.sperren()?;
        let id = SchulfachId::from_trusted(i.nummer());
        i.schulfaecher.insert(
            id,
            Schulfach {
                id,
                name: name.into(),
            },
        );
        Ok(id)
    }

    pub fn jahrgangsstufe_anlegen(
        &self,
        stufe: i64,
        bezeichnung: &str,
    ) -> Ergebnis<JahrgangsstufeId> {
        let mut i = self.sperren()?;
        let id = JahrgangsstufeId::from_trusted(i.nummer());
        i.jahrgangsstufen.insert(
            id,
            Jahrgangsstufe {
                id,
                stufe,
                bezeichnung: bezeichnung.into(),
            },
        );
        Ok(id)
    }

    pub fn lehrwerk_anlegen(
        &self,
        name: &str,
        band: &str,
        schulfach: Option<SchulfachId>,
    ) -> Ergebnis<LehrwerkId> {
        let mut i = self.sperren()?;
        let id = LehrwerkId::from_trusted(i.nummer());
        i.lehrwerke.insert(
            id,
            Lehrwerk {
                id,
                name: name.into(),
                band: band.into(),
                schulfach,
                jahrgangsstufe: None,
            },
        );
        Ok(id)
    }

    pub fn einheit_anlegen(
        &self,
        lehrwerk: LehrwerkId,
        name: &str,
        reihenfolge: i64,
    ) -> Ergebnis<EinheitId> {
        let mut i = self.sperren()?;
        let id = EinheitId::from_trusted(i.nummer());
        i.einheiten.insert(
            id,
            Einheit {
                id,
                lehrwerk,
                name: name.into(),
                reihenfolge,
            },
        );
        Ok(id)
    }

    /// Legt einen Block an; die Nummer aus `block.id` wird ersetzt.
    pub fn lernblock_anlegen(&self, block: Lernblock) -> Ergebnis<LernblockId> {
        let mut i = self.sperren()?;
        let id = LernblockId::from_trusted(i.nummer());
        i.bloecke.insert(id, Lernblock { id, ..block });
        Ok(id)
    }

    pub fn karte_anlegen(
        &self,
        block: LernblockId,
        begriff: &str,
        definition: &str,
    ) -> Ergebnis<KarteId> {
        let mut i = self.sperren()?;
        let id = KarteId::from_trusted(i.nummer());
        i.karten.insert(
            id,
            Karte {
                id,
                lernblock: block,
                begriff: begriff.into(),
                definition: definition.into(),
                beispiele: String::new(),
                zusatz_label: String::new(),
                zusatz_wert: String::new(),
            },
        );
        Ok(id)
    }

    /// Beschreibung und Thema eines Blocks (Offline-Abgleich).
    pub fn blocktexte_setzen(
        &self,
        block: LernblockId,
        beschreibung: &str,
        thema: &str,
    ) -> Ergebnis<()> {
        self.sperren()?
            .blocktexte
            .insert(block, (beschreibung.into(), thema.into()));
        Ok(())
    }

    /// Alle Felder einer Karte für die Offline-Nutzung; Nummer, Block, Begriff und Definition
    /// kommen aus der Karte, der Rest aus `felder`.
    pub fn offline_felder_setzen(&self, karte: KarteId, felder: Offlinekarte) -> Ergebnis<()> {
        self.sperren()?.offline.insert(karte, felder);
        Ok(())
    }

    pub fn benutzer_anlegen(
        &self,
        benutzername: &str,
        ist_mitarbeiter: bool,
    ) -> Ergebnis<BenutzerId> {
        let mut i = self.sperren()?;
        let id = BenutzerId::from_trusted(i.nummer());
        i.benutzer.insert(
            id,
            Benutzer {
                id,
                benutzername: benutzername.into(),
                vorname: String::new(),
                nachname: String::new(),
                ist_mitarbeiter,
            },
        );
        Ok(id)
    }

    /// Kennwort-Hash und `is_active` eines Kontos setzen (neue Konten: leerer Hash, aktiv).
    pub fn zugang_setzen(&self, benutzer: BenutzerId, hash: &str, aktiv: bool) -> Ergebnis<()> {
        self.sperren()?
            .kennwoerter
            .insert(benutzer, (hash.to_string(), aktiv));
        Ok(())
    }

    /// Die Pflicht zum Kennwortwechsel setzen.
    pub fn pflicht_setzen(&self, benutzer: BenutzerId, pflicht: bool) -> Ergebnis<()> {
        self.sperren()?.statistik(benutzer).muss_passwort_aendern = pflicht;
        Ok(())
    }

    /// `last_login` eines Kontos, falls gesetzt.
    pub fn letzte_anmeldung(&self, benutzer: BenutzerId) -> Ergebnis<Option<Zeitpunkt>> {
        Ok(self.sperren()?.letzte_anmeldung.get(&benutzer).copied())
    }

    /// Eine Antwort mit beliebigem Zeitstempel eintragen, ohne Stand und Statistik zu ändern.
    pub fn lernergebnis_eintragen(
        &self,
        benutzer: BenutzerId,
        ergebnis: Lernergebnis,
    ) -> Ergebnis<()> {
        self.sperren()?.ergebnisse.push((benutzer, ergebnis));
        Ok(())
    }

    /// Eine Tagessumme setzen.
    pub fn tagesstatistik_setzen(&self, benutzer: BenutzerId, tag: Tagesstatistik) -> Ergebnis<()> {
        self.sperren()?
            .tage
            .insert((benutzer, tag.lernblock, tag.datum), tag);
        Ok(())
    }

    /// Serie und letzten Lerntag eines Kontos setzen.
    pub fn serie_setzen(
        &self,
        benutzer: BenutzerId,
        serie: i64,
        letzter_lerntag: Option<NaiveDate>,
    ) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let s = i.statistik(benutzer);
        s.streak = serie;
        s.letzter_lerntag = letzter_lerntag;
        Ok(())
    }
}

impl Lernstoff for Speicher {
    async fn lernblock(&self, id: LernblockId) -> Ergebnis<Option<EingeordneterBlock>> {
        let i = self.sperren()?;
        Ok(i.bloecke.get(&id).map(|b| i.einordnen(b)))
    }

    async fn lernbloecke(&self) -> Ergebnis<Vec<EingeordneterBlock>> {
        let i = self.sperren()?;
        let mut liste: Vec<EingeordneterBlock> =
            i.bloecke.values().map(|b| i.einordnen(b)).collect();
        liste.sort_by(|a, b| {
            a.block
                .name
                .cmp(&b.block.name)
                .then(a.block.id.cmp(&b.block.id))
        });
        Ok(liste)
    }

    async fn karten_des_blocks(&self, block: LernblockId) -> Ergebnis<Vec<Karte>> {
        let i = self.sperren()?;
        let mut liste: Vec<Karte> = i
            .karten
            .values()
            .filter(|k| k.lernblock == block)
            .cloned()
            .collect();
        sortiere_karten(&mut liste);
        Ok(liste)
    }

    async fn karte(&self, id: KarteId) -> Ergebnis<Option<Karte>> {
        Ok(self.sperren()?.karten.get(&id).cloned())
    }

    async fn karten(&self, ids: &[KarteId]) -> Ergebnis<Vec<Karte>> {
        let i = self.sperren()?;
        let ids: BTreeSet<KarteId> = ids.iter().copied().collect();
        let mut liste: Vec<Karte> = ids
            .iter()
            .filter_map(|id| i.karten.get(id).cloned())
            .collect();
        sortiere_karten(&mut liste);
        Ok(liste)
    }

    async fn schulfaecher(&self) -> Ergebnis<Vec<Schulfach>> {
        let mut liste: Vec<Schulfach> = self.sperren()?.schulfaecher.values().cloned().collect();
        liste.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(liste)
    }

    async fn jahrgangsstufen(&self) -> Ergebnis<Vec<Jahrgangsstufe>> {
        let mut liste: Vec<Jahrgangsstufe> =
            self.sperren()?.jahrgangsstufen.values().cloned().collect();
        liste.sort_by_key(|j| (j.stufe, j.id));
        Ok(liste)
    }

    async fn lehrwerk(&self, id: LehrwerkId) -> Ergebnis<Option<Lehrwerk>> {
        Ok(self.sperren()?.lehrwerke.get(&id).cloned())
    }

    async fn einheit(&self, id: EinheitId) -> Ergebnis<Option<Einheit>> {
        Ok(self.sperren()?.einheiten.get(&id).cloned())
    }
}

impl Offline for Speicher {
    async fn offline_bloecke(&self, ids: &[LernblockId]) -> Ergebnis<Vec<Offlineblock>> {
        let i = self.sperren()?;
        let ids: BTreeSet<LernblockId> = ids.iter().copied().collect();
        let mut liste: Vec<Offlineblock> = ids
            .iter()
            .filter_map(|id| i.bloecke.get(id))
            .map(|b| {
                let (beschreibung, thema) = i.blocktexte.get(&b.id).cloned().unwrap_or_default();
                Offlineblock {
                    id: b.id,
                    name: b.name.clone(),
                    beschreibung,
                    thema,
                    bidirektional: b.bidirektional,
                }
            })
            .collect();
        liste.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(liste)
    }

    async fn offline_karten(&self, bloecke: &[LernblockId]) -> Ergebnis<Vec<Offlinekarte>> {
        let i = self.sperren()?;
        let mut karten: Vec<Karte> = i
            .karten
            .values()
            .filter(|k| bloecke.contains(&k.lernblock))
            .cloned()
            .collect();
        sortiere_karten(&mut karten);
        Ok(karten
            .into_iter()
            .map(|k| {
                let rest = i
                    .offline
                    .get(&k.id)
                    .cloned()
                    .unwrap_or_else(|| Offlinekarte {
                        id: k.id,
                        lernblock: k.lernblock,
                        begriff: String::new(),
                        definition: String::new(),
                        beispiele: String::new(),
                        beispiel_json: "{}".into(),
                        zusatz_label: String::new(),
                        zusatz_wert: String::new(),
                        zusatz_json: "{}".into(),
                        tags: "[]".into(),
                        seite: String::new(),
                    });
                Offlinekarte {
                    id: k.id,
                    lernblock: k.lernblock,
                    begriff: k.begriff,
                    definition: k.definition,
                    ..rest
                }
            })
            .collect())
    }
}

impl Zugang for Speicher {
    async fn anmeldekonto(&self, benutzername: &str) -> Ergebnis<Option<Anmeldekonto>> {
        let i = self.sperren()?;
        Ok(i.benutzer
            .values()
            .find(|b| b.benutzername == benutzername)
            .map(|b| {
                let (hash, aktiv) = i
                    .kennwoerter
                    .get(&b.id)
                    .cloned()
                    .unwrap_or_else(|| (String::new(), true));
                Anmeldekonto {
                    id: b.id,
                    kennwort_hash: hash,
                    aktiv,
                }
            }))
    }

    async fn sitzung_eroeffnen(
        &self,
        benutzer: BenutzerId,
        token_hash: &str,
        ablauf: Zeitpunkt,
        jetzt: Zeitpunkt,
    ) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        if !i.benutzer.contains_key(&benutzer) {
            return Err(Fehler(format!("Konto {benutzer} gibt es nicht")));
        }
        i.sitzungen
            .insert(token_hash.to_string(), (benutzer, ablauf));
        i.letzte_anmeldung.insert(benutzer, jetzt);
        Ok(())
    }

    async fn sitzungskonto(
        &self,
        token_hash: &str,
        jetzt: Zeitpunkt,
    ) -> Ergebnis<Option<Sitzungskonto>> {
        let mut i = self.sperren()?;
        let Some((benutzer, ablauf)) = i.sitzungen.get(token_hash).copied() else {
            return Ok(None);
        };
        let aktiv = i.kennwoerter.get(&benutzer).is_none_or(|(_, a)| *a);
        let Some(konto) = i
            .benutzer
            .get(&benutzer)
            .cloned()
            .filter(|_| aktiv && jetzt < ablauf)
        else {
            return Ok(None);
        };
        let muss_passwort_aendern = i.statistik(benutzer).muss_passwort_aendern;
        let daten = i
            .sitzungsdaten
            .get(token_hash)
            .cloned()
            .unwrap_or_else(|| "{}".to_string());
        Ok(Some(Sitzungskonto {
            benutzer: konto,
            muss_passwort_aendern,
            daten,
        }))
    }

    async fn sitzungsdaten_setzen(&self, token_hash: &str, daten: &str) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        if i.sitzungen.contains_key(token_hash) {
            i.sitzungsdaten
                .insert(token_hash.to_string(), daten.to_string());
        }
        Ok(())
    }

    async fn sitzung_beenden(&self, token_hash: &str) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        i.sitzungen.remove(token_hash);
        i.sitzungsdaten.remove(token_hash);
        Ok(())
    }

    async fn kennwort_hash(&self, benutzer: BenutzerId) -> Ergebnis<Option<String>> {
        let i = self.sperren()?;
        if !i.benutzer.contains_key(&benutzer) {
            return Ok(None);
        }
        Ok(Some(
            i.kennwoerter
                .get(&benutzer)
                .map(|(h, _)| h.clone())
                .unwrap_or_default(),
        ))
    }

    async fn kennwort_setzen(
        &self,
        benutzer: BenutzerId,
        kennwort_hash: &str,
        behalten: &str,
    ) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        if !i.benutzer.contains_key(&benutzer) {
            return Err(Fehler(format!("Konto {benutzer} gibt es nicht")));
        }
        let aktiv = i.kennwoerter.get(&benutzer).is_none_or(|(_, a)| *a);
        i.kennwoerter
            .insert(benutzer, (kennwort_hash.to_string(), aktiv));
        i.statistik(benutzer).muss_passwort_aendern = false;
        i.sitzungen
            .retain(|hash, (wer, _)| *wer != benutzer || hash == behalten);
        let bleiben: Vec<String> = i.sitzungen.keys().cloned().collect();
        i.sitzungsdaten.retain(|hash, _| bleiben.contains(hash));
        Ok(())
    }
}

impl Lernstand for Speicher {
    async fn kartenstaende_sichern(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
        heute: NaiveDate,
    ) -> Ergebnis<Vec<Kartenstand>> {
        let mut i = self.sperren()?;
        let mut liste = Vec::with_capacity(karten.len());
        for karte in karten {
            if !i.karten.contains_key(karte) {
                return Err(Fehler(format!("Karte {karte} gibt es nicht")));
            }
            let stand = i
                .staende
                .entry((benutzer, *karte))
                .or_insert_with(|| Kartenstand::neu(benutzer, *karte, heute));
            liste.push(stand.clone());
        }
        Ok(liste)
    }

    async fn kartenstaende(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
    ) -> Ergebnis<Vec<Kartenstand>> {
        let i = self.sperren()?;
        Ok(karten
            .iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .filter_map(|k| i.staende.get(&(benutzer, *k)).cloned())
            .collect())
    }

    async fn kartenstaende_speichern(&self, staende: &[Kartenstand]) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        if let Some(s) = staende.iter().find(|s| !i.karten.contains_key(&s.karte)) {
            return Err(Fehler(format!("Karte {} gibt es nicht", s.karte)));
        }
        for s in staende {
            i.staende.insert((s.benutzer, s.karte), s.clone());
        }
        Ok(())
    }

    async fn antwort_buchen(&self, b: &Antwortbuchung) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        if !i.karten.contains_key(&b.stand.karte) {
            return Err(Fehler(format!("Karte {} gibt es nicht", b.stand.karte)));
        }
        i.staende
            .insert((b.stand.benutzer, b.stand.karte), b.stand.clone());
        i.ergebnisse.push((b.benutzer, b.ergebnis.clone()));
        let tag = i
            .tage
            .entry((b.benutzer, b.lernblock, b.heute))
            .or_insert_with(|| Tagesstatistik {
                lernblock: b.lernblock,
                datum: b.heute,
                gelernt: 0,
                richtig: 0,
                falsch: 0,
            });
        tag.gelernt += 1;
        if b.ergebnis.richtig {
            tag.richtig += 1;
        } else {
            tag.falsch += 1;
        }
        let s = i.statistik(b.benutzer);
        s.gesamt_gelernt += 1;
        if b.ergebnis.richtig {
            s.gesamt_richtig += 1;
        }
        if let Some((serie, tag)) = b.serie {
            s.streak = serie;
            s.letzter_lerntag = Some(tag);
        }
        Ok(())
    }

    async fn lernergebnisse(
        &self,
        benutzer: BenutzerId,
        karten: &[KarteId],
    ) -> Ergebnis<Vec<Lernergebnis>> {
        let i = self.sperren()?;
        let karten: BTreeSet<KarteId> = karten.iter().copied().collect();
        let mut liste: Vec<(usize, Lernergebnis)> = i
            .ergebnisse
            .iter()
            .enumerate()
            .filter(|(_, (b, e))| *b == benutzer && karten.contains(&e.karte))
            .map(|(n, (_, e))| (n, e.clone()))
            .collect();
        liste.sort_by_key(|(n, e)| (e.zeitstempel, *n));
        Ok(liste.into_iter().map(|(_, e)| e).collect())
    }

    async fn lernergebnisse_zwischen(
        &self,
        benutzer: BenutzerId,
        von: Zeitpunkt,
        bis: Zeitpunkt,
        bloecke: Option<&[LernblockId]>,
    ) -> Ergebnis<Vec<Lernergebnis>> {
        let i = self.sperren()?;
        let mut liste: Vec<(usize, Lernergebnis)> = i
            .ergebnisse
            .iter()
            .enumerate()
            .filter(|(_, (b, e))| *b == benutzer && von <= e.zeitstempel && e.zeitstempel < bis)
            .filter(|(_, (_, e))| {
                bloecke.is_none_or(|bl| {
                    i.karten
                        .get(&e.karte)
                        .is_some_and(|k| bl.contains(&k.lernblock))
                })
            })
            .map(|(n, (_, e))| (n, e.clone()))
            .collect();
        liste.sort_by_key(|(n, e)| (e.zeitstempel, *n));
        Ok(liste.into_iter().map(|(_, e)| e).collect())
    }

    async fn tagesstatistiken(
        &self,
        benutzer: BenutzerId,
        block: LernblockId,
        ab: NaiveDate,
    ) -> Ergebnis<Vec<Tagesstatistik>> {
        let i = self.sperren()?;
        Ok(i.tage
            .iter()
            .filter(|((b, l, d), _)| *b == benutzer && *l == block && *d >= ab)
            .map(|(_, t)| t.clone())
            .collect())
    }

    async fn benutzerstatistik(&self, benutzer: BenutzerId) -> Ergebnis<Benutzerstatistik> {
        Ok(self.sperren()?.statistik(benutzer).clone())
    }

    async fn bevorzugten_modus_setzen(
        &self,
        benutzer: BenutzerId,
        modus: Lernmodus,
    ) -> Ergebnis<()> {
        self.sperren()?.statistik(benutzer).bevorzugter_modus = modus.schluessel().to_string();
        Ok(())
    }

    async fn gewaehlte_bloecke(&self, benutzer: BenutzerId) -> Ergebnis<Vec<LernblockId>> {
        Ok(self
            .sperren()?
            .wahl
            .get(&benutzer)
            .cloned()
            .unwrap_or_default())
    }

    async fn blockwahl_aendern(
        &self,
        benutzer: BenutzerId,
        dazu: &[LernblockId],
        weg: &[LernblockId],
    ) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let vorhanden: Vec<LernblockId> = dazu
            .iter()
            .copied()
            .filter(|id| i.bloecke.contains_key(id))
            .collect();
        let wahl = i.wahl.entry(benutzer).or_default();
        wahl.retain(|id| !weg.contains(id));
        for id in vorhanden {
            if !wahl.contains(&id) {
                wahl.push(id);
            }
        }
        Ok(())
    }
}

impl Konten for Speicher {
    async fn benutzer(&self, id: BenutzerId) -> Ergebnis<Option<Benutzer>> {
        Ok(self.sperren()?.benutzer.get(&id).cloned())
    }

    async fn profil_speichern(
        &self,
        benutzer: BenutzerId,
        vorname: &str,
        nachname: &str,
        jahrgangsstufe: Option<JahrgangsstufeId>,
    ) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let Some(konto) = i.benutzer.get_mut(&benutzer) else {
            return Err(Fehler(format!("Konto {benutzer} gibt es nicht")));
        };
        konto.vorname = vorname.into();
        konto.nachname = nachname.into();
        i.statistik(benutzer).bevorzugte_jahrgangsstufe = jahrgangsstufe;
        Ok(())
    }
}

impl Uebungssets for Speicher {
    async fn tests(&self, benutzer: BenutzerId) -> Ergebnis<Vec<Test>> {
        let mut liste: Vec<Test> = self
            .sperren()?
            .tests
            .values()
            .filter(|t| t.benutzer == benutzer)
            .cloned()
            .collect();
        liste.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
        Ok(liste)
    }

    async fn test(&self, benutzer: BenutzerId, id: TestId) -> Ergebnis<Option<Test>> {
        Ok(self
            .sperren()?
            .tests
            .get(&id)
            .filter(|t| t.benutzer == benutzer)
            .cloned())
    }

    async fn test_anlegen(
        &self,
        benutzer: BenutzerId,
        name: &str,
        beschreibung: &str,
    ) -> Ergebnis<Benennung> {
        let mut i = self.sperren()?;
        if !i.name_frei(benutzer, name, None) {
            return Ok(Benennung::NameVergeben);
        }
        let id = TestId::from_trusted(i.nummer());
        i.tests.insert(
            id,
            Test {
                id,
                benutzer,
                name: name.into(),
                beschreibung: beschreibung.into(),
                karten: Vec::new(),
            },
        );
        Ok(Benennung::Gespeichert(id))
    }

    async fn test_mit_namen(&self, benutzer: BenutzerId, name: &str) -> Ergebnis<TestId> {
        let mut i = self.sperren()?;
        if let Some(t) = i
            .tests
            .values()
            .find(|t| t.benutzer == benutzer && t.name == name)
        {
            return Ok(t.id);
        }
        let id = TestId::from_trusted(i.nummer());
        i.tests.insert(
            id,
            Test {
                id,
                benutzer,
                name: name.into(),
                beschreibung: String::new(),
                karten: Vec::new(),
            },
        );
        Ok(id)
    }

    async fn test_aendern(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        name: &str,
        beschreibung: &str,
    ) -> Ergebnis<Benennung> {
        let mut i = self.sperren()?;
        if !i.name_frei(benutzer, name, Some(id)) {
            return Ok(Benennung::NameVergeben);
        }
        match i.tests.get_mut(&id).filter(|t| t.benutzer == benutzer) {
            Some(t) => {
                t.name = name.into();
                t.beschreibung = beschreibung.into();
                Ok(Benennung::Gespeichert(id))
            }
            None => Err(Fehler(format!("Test {id} gibt es für das Konto nicht"))),
        }
    }

    async fn test_loeschen(&self, benutzer: BenutzerId, id: TestId) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        if i.tests.get(&id).is_some_and(|t| t.benutzer == benutzer) {
            i.tests.remove(&id);
        }
        Ok(())
    }

    async fn karten_aufnehmen(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        karten: &[KarteId],
    ) -> Ergebnis<usize> {
        let mut i = self.sperren()?;
        let vorhanden: Vec<KarteId> = karten
            .iter()
            .copied()
            .filter(|k| i.karten.contains_key(k))
            .collect();
        let Some(test) = i.tests.get_mut(&id).filter(|t| t.benutzer == benutzer) else {
            return Err(Fehler(format!("Test {id} gibt es für das Konto nicht")));
        };
        let mut dazu = 0;
        for k in vorhanden {
            if !test.karten.contains(&k) {
                test.karten.push(k);
                dazu += 1;
            }
        }
        Ok(dazu)
    }

    async fn karte_herausnehmen(
        &self,
        benutzer: BenutzerId,
        id: TestId,
        karte: KarteId,
    ) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        if let Some(test) = i.tests.get_mut(&id).filter(|t| t.benutzer == benutzer) {
            test.karten.retain(|k| *k != karte);
        }
        Ok(())
    }
}
