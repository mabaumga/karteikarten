//! JSON-Upload im Speicher (Port `Einspielen`, Paket 5f). Der Plan läuft auf einer Kopie des
//! Bestands; erst wenn jeder Schritt gelingt, ersetzt die Kopie das Original (wie eine
//! Transaktion: bei einem Fehler bleibt alles, wie es war).

use karteikarten_domain::id::{
    EinheitId, JahrgangsstufeId, KarteId, LehrwerkId, LernblockId, SchulfachId,
};
use karteikarten_domain::lerninhalt::Karteninhalt;
use karteikarten_domain::lernstoff::{
    Einheit, Jahrgangsstufe, Karte, Lehrwerk, Lernblock, Schulfach,
};
use karteikarten_domain::ports::{
    Bestandsblock, Bestandsbuch, Bestandskapitel, Bestandskarte, Bezug, Einspielen, Einspielplan,
    Ergebnis, Fehler, Offlinekarte, Zeitpunkt,
};

use crate::{Inhalt, Speicher, sortiere_karten};

impl Inhalt {
    fn offlinekarte(&self, k: &Karte) -> Offlinekarte {
        let rest = self.offline.get(&k.id);
        Offlinekarte {
            id: k.id,
            lernblock: k.lernblock,
            begriff: k.begriff.clone(),
            definition: k.definition.clone(),
            beispiele: k.beispiele.clone(),
            beispiel_json: rest.map_or_else(|| "{}".into(), |r| r.beispiel_json.clone()),
            zusatz_label: k.zusatz_label.clone(),
            zusatz_wert: k.zusatz_wert.clone(),
            zusatz_json: rest.map_or_else(|| "{}".into(), |r| r.zusatz_json.clone()),
            tags: rest.map_or_else(|| "[]".into(), |r| r.tags.clone()),
            seite: rest.map(|r| r.seite.clone()).unwrap_or_default(),
        }
    }

    fn karte_schreiben(&mut self, id: KarteId, block: LernblockId, k: &Karteninhalt) {
        self.karten.insert(
            id,
            Karte {
                id,
                lernblock: block,
                begriff: k.begriff.clone(),
                definition: k.definition.clone(),
                beispiele: k.beispiele.clone(),
                zusatz_label: k.zusatz_label.clone(),
                zusatz_wert: k.zusatz_wert.clone(),
            },
        );
        self.offline.insert(
            id,
            Offlinekarte {
                id,
                lernblock: block,
                begriff: k.begriff.clone(),
                definition: k.definition.clone(),
                beispiele: k.beispiele.clone(),
                beispiel_json: k.beispiel_json.als_text(),
                zusatz_label: k.zusatz_label.clone(),
                zusatz_wert: k.zusatz_wert.clone(),
                zusatz_json: k.zusatz_json.als_text(),
                tags: k.tags.als_text(),
                seite: k.seite.clone(),
            },
        );
    }

    fn plan_ausfuehren(&mut self, plan: &Einspielplan) -> Ergebnis<LehrwerkId> {
        let p = &plan.buch;
        let schulfach = match &p.schulfach {
            Bezug::Vorhanden(id) if self.schulfaecher.contains_key(id) => *id,
            Bezug::Vorhanden(id) => return Err(Fehler(format!("Schulfach {id} gibt es nicht"))),
            Bezug::Neu(name) => {
                let id = SchulfachId::from_trusted(self.nummer());
                self.schulfaecher.insert(
                    id,
                    Schulfach {
                        id,
                        name: name.clone(),
                    },
                );
                id
            }
        };
        let jahrgangsstufe = match &p.jahrgangsstufe {
            None => None,
            Some(Bezug::Vorhanden(id)) if self.jahrgangsstufen.contains_key(id) => Some(*id),
            Some(Bezug::Vorhanden(id)) => {
                return Err(Fehler(format!("Jahrgangsstufe {id} gibt es nicht")));
            }
            Some(Bezug::Neu(stufe)) => {
                let id = JahrgangsstufeId::from_trusted(self.nummer());
                self.jahrgangsstufen.insert(
                    id,
                    Jahrgangsstufe {
                        id,
                        stufe: *stufe,
                        bezeichnung: String::new(),
                    },
                );
                Some(id)
            }
        };
        let buch = match p.id {
            Some(id) => {
                let lw = self
                    .lehrwerke
                    .get_mut(&id)
                    .ok_or_else(|| Fehler(format!("Buch {id} gibt es nicht")))?;
                lw.schulfach = Some(schulfach);
                lw.jahrgangsstufe = jahrgangsstufe;
                id
            }
            None => {
                let id = LehrwerkId::from_trusted(self.nummer());
                self.lehrwerke.insert(
                    id,
                    Lehrwerk {
                        id,
                        name: p.name.clone(),
                        band: p.band.clone(),
                        schulfach: Some(schulfach),
                        jahrgangsstufe,
                    },
                );
                id
            }
        };
        self.verlage.insert(buch, p.verlag.clone());
        self.sprachen.insert(buch, p.sprachen.clone());

        for k in &plan.kapitel {
            let kapitel = match k.id {
                Some(id) => {
                    let e = self
                        .einheiten
                        .get_mut(&id)
                        .filter(|e| e.lehrwerk == buch)
                        .ok_or_else(|| Fehler(format!("Kapitel {id} gibt es nicht")))?;
                    e.reihenfolge = k.reihenfolge;
                    id
                }
                None => {
                    let id = EinheitId::from_trusted(self.nummer());
                    self.einheiten.insert(
                        id,
                        Einheit {
                            id,
                            lehrwerk: buch,
                            name: k.name.clone(),
                            reihenfolge: k.reihenfolge,
                        },
                    );
                    id
                }
            };
            self.kapiteltexte.insert(kapitel, k.beschreibung.clone());

            for b in &k.bloecke {
                let block = match b.id {
                    Some(id) => {
                        let alt = self
                            .bloecke
                            .get_mut(&id)
                            .filter(|x| x.einheit == Some(kapitel))
                            .ok_or_else(|| Fehler(format!("Block {id} gibt es nicht")))?;
                        alt.beschreibung.clone_from(&b.beschreibung);
                        alt.bidirektional = b.bidirektional;
                        id
                    }
                    None => {
                        let id = LernblockId::from_trusted(self.nummer());
                        self.bloecke.insert(
                            id,
                            Lernblock {
                                id,
                                name: b.name.clone(),
                                schulfach: Some(schulfach),
                                jahrgangsstufe,
                                einheit: Some(kapitel),
                                bidirektional: b.bidirektional,
                                vorderseite: None,
                                rueckseite: None,
                                beschreibung: b.beschreibung.clone(),
                                lehrbuch: String::new(),
                            },
                        );
                        id
                    }
                };
                self.blockfelder.insert(block, b.feld_konfiguration.clone());
                for (id, inhalt) in &b.aendern {
                    if !self.karten.get(id).is_some_and(|x| x.lernblock == block) {
                        return Err(Fehler(format!("Karte {id} gibt es nicht")));
                    }
                    self.karte_schreiben(*id, block, inhalt);
                }
                for inhalt in &b.neu {
                    if self
                        .karten
                        .values()
                        .any(|x| x.lernblock == block && x.begriff == inhalt.begriff)
                    {
                        return Err(Fehler(format!("Begriff {} doppelt", inhalt.begriff)));
                    }
                    let id = KarteId::from_trusted(self.nummer());
                    self.karte_schreiben(id, block, inhalt);
                }
                if plan.entfernen {
                    let weg: Vec<KarteId> = b.fehlend.iter().map(|f| f.id).collect();
                    if weg
                        .iter()
                        .any(|id| !self.karten.get(id).is_some_and(|x| x.lernblock == block))
                    {
                        return Err(Fehler("Karte zum Entfernen gibt es nicht".into()));
                    }
                    self.karten_weg(&weg);
                }
            }
        }
        self.protokolle.push(plan.protokoll.clone());
        Ok(buch)
    }
}

impl Speicher {
    /// Die Einträge des Importprotokolls (nur für Tests).
    pub fn protokolle(&self) -> Ergebnis<Vec<karteikarten_domain::ports::Protokoll>> {
        Ok(self.sperren()?.protokolle.clone())
    }
}

impl Einspielen for Speicher {
    async fn einspielbestand(&self, name: &str, band: &str) -> Ergebnis<Option<Bestandsbuch>> {
        let i = self.sperren()?;
        let Some(lw) = i
            .lehrwerke
            .values()
            .find(|l| l.name == name && l.band == band)
        else {
            return Ok(None);
        };
        let kapitel = i
            .einheiten
            .values()
            .filter(|e| e.lehrwerk == lw.id)
            .map(|e| {
                let mut bloecke: Vec<&Lernblock> = i
                    .bloecke
                    .values()
                    .filter(|b| b.einheit == Some(e.id))
                    .collect();
                bloecke.sort_by(|a, b| (&a.name, a.id).cmp(&(&b.name, b.id)));
                Bestandskapitel {
                    id: e.id,
                    name: e.name.clone(),
                    bloecke: bloecke
                        .into_iter()
                        .map(|b| {
                            let mut karten: Vec<Karte> = i
                                .karten
                                .values()
                                .filter(|k| k.lernblock == b.id)
                                .cloned()
                                .collect();
                            sortiere_karten(&mut karten);
                            Bestandsblock {
                                id: b.id,
                                name: b.name.clone(),
                                karten: karten
                                    .iter()
                                    .map(|k| Bestandskarte {
                                        felder: i.offlinekarte(k),
                                        lernstaende: i
                                            .staende
                                            .keys()
                                            .filter(|(_, karte)| *karte == k.id)
                                            .count(),
                                        antworten: i
                                            .ergebnisse
                                            .iter()
                                            .filter(|(_, e)| e.karte == k.id)
                                            .count(),
                                    })
                                    .collect(),
                            }
                        })
                        .collect(),
                }
            })
            .collect();
        Ok(Some(Bestandsbuch {
            id: lw.id,
            verlag: i.verlage.get(&lw.id).cloned().unwrap_or_default(),
            sprachen: i
                .sprachen
                .get(&lw.id)
                .cloned()
                .unwrap_or_else(|| "[]".into()),
            jahrgangsstufe: lw.jahrgangsstufe,
            kapitel,
        }))
    }

    async fn einspielen(&self, plan: &Einspielplan, _jetzt: Zeitpunkt) -> Ergebnis<LehrwerkId> {
        let mut i = self.sperren()?;
        let mut kopie = i.clone();
        let buch = kopie.plan_ausfuehren(plan)?;
        *i = kopie;
        Ok(buch)
    }
}
