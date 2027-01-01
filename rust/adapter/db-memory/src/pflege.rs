//! Verwaltung des Lernstoffs im Speicher (Port `Pflege`, Welle 5). Löschen nimmt mit, was Django
//! per Kaskade mitnimmt (Entscheidung E4).

use karteikarten_domain::id::{BenutzerId, EinheitId, KarteId, LehrwerkId, LernblockId};
use karteikarten_domain::lernstoff::{Einheit, Karte, Lehrwerk, Lernblock};
use karteikarten_domain::ports::{
    Blockdaten, Buch, Buchdaten, Ergebnis, Fehler, Kapitel, Kapiteldaten, Kartendaten, Pflege,
    Zeitpunkt,
};

use crate::{Inhalt, Speicher};

impl Inhalt {
    fn buch(&self, lehrwerk: &Lehrwerk) -> Buch {
        Buch {
            lehrwerk: lehrwerk.clone(),
            verlag: self.verlage.get(&lehrwerk.id).cloned().unwrap_or_default(),
        }
    }

    fn kapitel(&self, einheit: &Einheit) -> Kapitel {
        Kapitel {
            einheit: einheit.clone(),
            beschreibung: self
                .kapiteltexte
                .get(&einheit.id)
                .cloned()
                .unwrap_or_default(),
        }
    }

    pub(crate) fn karten_weg(&mut self, weg: &[KarteId]) {
        self.karten.retain(|id, _| !weg.contains(id));
        self.staende.retain(|(_, k), _| !weg.contains(k));
        self.ergebnisse.retain(|(_, e)| !weg.contains(&e.karte));
        self.offline.retain(|k, _| !weg.contains(k));
        for t in self.tests.values_mut() {
            t.karten.retain(|k| !weg.contains(k));
        }
    }
}

impl Pflege for Speicher {
    async fn buecher(&self) -> Ergebnis<Vec<Buch>> {
        let i = self.sperren()?;
        let mut liste: Vec<Buch> = i.lehrwerke.values().map(|l| i.buch(l)).collect();
        liste.sort_by(|a, b| {
            (&a.lehrwerk.name, &a.lehrwerk.band, a.lehrwerk.id).cmp(&(
                &b.lehrwerk.name,
                &b.lehrwerk.band,
                b.lehrwerk.id,
            ))
        });
        Ok(liste)
    }

    async fn kapitel_des_buchs(&self, buch: LehrwerkId) -> Ergebnis<Vec<Kapitel>> {
        let i = self.sperren()?;
        let mut liste: Vec<Kapitel> = i
            .einheiten
            .values()
            .filter(|e| e.lehrwerk == buch)
            .map(|e| i.kapitel(e))
            .collect();
        liste.sort_by(|a, b| {
            (a.einheit.reihenfolge, &a.einheit.name, a.einheit.id).cmp(&(
                b.einheit.reihenfolge,
                &b.einheit.name,
                b.einheit.id,
            ))
        });
        Ok(liste)
    }

    async fn kapitel(&self, id: EinheitId) -> Ergebnis<Option<Kapitel>> {
        let i = self.sperren()?;
        Ok(i.einheiten.get(&id).map(|e| i.kapitel(e)))
    }

    async fn block_anlegen(
        &self,
        d: &Blockdaten,
        benutzer: BenutzerId,
        _jetzt: Zeitpunkt,
    ) -> Ergebnis<LernblockId> {
        let mut i = self.sperren()?;
        let id = LernblockId::from_trusted(i.nummer());
        i.bloecke.insert(
            id,
            Lernblock {
                id,
                name: d.name.clone(),
                schulfach: None,
                jahrgangsstufe: None,
                einheit: d.einheit,
                bidirektional: d.bidirektional,
                vorderseite: None,
                rueckseite: None,
                beschreibung: d.beschreibung.clone(),
                lehrbuch: d.lehrbuch.clone(),
            },
        );
        i.wahl.entry(benutzer).or_default().push(id);
        Ok(id)
    }

    async fn block_aendern(
        &self,
        id: LernblockId,
        d: &Blockdaten,
        _jetzt: Zeitpunkt,
    ) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let block = i
            .bloecke
            .get_mut(&id)
            .ok_or_else(|| Fehler(format!("Block {id} gibt es nicht")))?;
        block.name.clone_from(&d.name);
        block.beschreibung.clone_from(&d.beschreibung);
        block.lehrbuch.clone_from(&d.lehrbuch);
        block.bidirektional = d.bidirektional;
        block.einheit = d.einheit;
        Ok(())
    }

    async fn block_loeschen(&self, id: LernblockId) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let weg: Vec<KarteId> = i
            .karten
            .values()
            .filter(|k| k.lernblock == id)
            .map(|k| k.id)
            .collect();
        i.karten_weg(&weg);
        i.bloecke.remove(&id);
        i.blocktexte.remove(&id);
        i.blockfelder.remove(&id);
        i.tage.retain(|(_, b, _), _| *b != id);
        for liste in i.wahl.values_mut() {
            liste.retain(|b| *b != id);
        }
        Ok(())
    }

    async fn karte_anlegen(
        &self,
        block: LernblockId,
        d: &Kartendaten,
        _jetzt: Zeitpunkt,
    ) -> Ergebnis<KarteId> {
        let mut i = self.sperren()?;
        if !i.bloecke.contains_key(&block) {
            return Err(Fehler(format!("Block {block} gibt es nicht")));
        }
        if i.karten
            .values()
            .any(|k| k.lernblock == block && k.begriff == d.begriff)
        {
            return Err(Fehler(format!("Begriff {} doppelt", d.begriff)));
        }
        let id = KarteId::from_trusted(i.nummer());
        i.karten.insert(
            id,
            Karte {
                id,
                lernblock: block,
                begriff: d.begriff.clone(),
                definition: d.definition.clone(),
                beispiele: d.beispiele.clone(),
                zusatz_label: d.zusatz_label.clone(),
                zusatz_wert: d.zusatz_wert.clone(),
            },
        );
        Ok(id)
    }

    async fn karte_aendern(&self, id: KarteId, d: &Kartendaten, _jetzt: Zeitpunkt) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let karte = i
            .karten
            .get_mut(&id)
            .ok_or_else(|| Fehler(format!("Karte {id} gibt es nicht")))?;
        karte.begriff.clone_from(&d.begriff);
        karte.definition.clone_from(&d.definition);
        karte.beispiele.clone_from(&d.beispiele);
        karte.zusatz_label.clone_from(&d.zusatz_label);
        karte.zusatz_wert.clone_from(&d.zusatz_wert);
        Ok(())
    }

    async fn karte_loeschen(&self, id: KarteId) -> Ergebnis<()> {
        self.sperren()?.karten_weg(&[id]);
        Ok(())
    }

    async fn buch_anlegen(&self, d: &Buchdaten, _jetzt: Zeitpunkt) -> Ergebnis<LehrwerkId> {
        let mut i = self.sperren()?;
        let id = LehrwerkId::from_trusted(i.nummer());
        i.lehrwerke.insert(
            id,
            Lehrwerk {
                id,
                name: d.name.clone(),
                band: d.band.clone(),
                schulfach: d.schulfach,
                jahrgangsstufe: d.jahrgangsstufe,
            },
        );
        i.verlage.insert(id, d.verlag.clone());
        Ok(id)
    }

    async fn buch_aendern(&self, id: LehrwerkId, d: &Buchdaten) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let lw = i
            .lehrwerke
            .get_mut(&id)
            .ok_or_else(|| Fehler(format!("Buch {id} gibt es nicht")))?;
        lw.name.clone_from(&d.name);
        lw.band.clone_from(&d.band);
        lw.schulfach = d.schulfach;
        lw.jahrgangsstufe = d.jahrgangsstufe;
        i.verlage.insert(id, d.verlag.clone());
        Ok(())
    }

    async fn buch_loeschen(&self, id: LehrwerkId) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let kapitel: Vec<EinheitId> = i
            .einheiten
            .values()
            .filter(|e| e.lehrwerk == id)
            .map(|e| e.id)
            .collect();
        for b in i.bloecke.values_mut() {
            if b.einheit.is_some_and(|e| kapitel.contains(&e)) {
                b.einheit = None;
            }
        }
        i.einheiten.retain(|e, _| !kapitel.contains(e));
        i.kapiteltexte.retain(|e, _| !kapitel.contains(e));
        i.lehrwerke.remove(&id);
        i.verlage.remove(&id);
        i.sprachen.remove(&id);
        Ok(())
    }

    async fn kapitel_anlegen(&self, buch: LehrwerkId, d: &Kapiteldaten) -> Ergebnis<EinheitId> {
        let mut i = self.sperren()?;
        if !i.lehrwerke.contains_key(&buch) {
            return Err(Fehler(format!("Buch {buch} gibt es nicht")));
        }
        let id = EinheitId::from_trusted(i.nummer());
        i.einheiten.insert(
            id,
            Einheit {
                id,
                lehrwerk: buch,
                name: d.name.clone(),
                reihenfolge: d.reihenfolge,
            },
        );
        i.kapiteltexte.insert(id, d.beschreibung.clone());
        Ok(id)
    }

    async fn kapitel_aendern(&self, id: EinheitId, d: &Kapiteldaten) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        let e = i
            .einheiten
            .get_mut(&id)
            .ok_or_else(|| Fehler(format!("Kapitel {id} gibt es nicht")))?;
        e.name.clone_from(&d.name);
        e.reihenfolge = d.reihenfolge;
        i.kapiteltexte.insert(id, d.beschreibung.clone());
        Ok(())
    }

    async fn kapitel_loeschen(&self, id: EinheitId) -> Ergebnis<()> {
        let mut i = self.sperren()?;
        for b in i.bloecke.values_mut() {
            if b.einheit == Some(id) {
                b.einheit = None;
            }
        }
        i.einheiten.remove(&id);
        i.kapiteltexte.remove(&id);
        Ok(())
    }
}
