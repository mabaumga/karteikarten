//! Benutzerverwaltung und Sicherung im Speicher (Ports `Kontenpflege` und `Sicherung`, Paket 5e).
//! Löschen nimmt mit, was Django per Kaskade mitnimmt (Entscheidung E4).

use karteikarten_domain::id::BenutzerId;
use karteikarten_domain::ports::{
    Benutzer, Ergebnis, Exportblock, Exportbuch, Exportkapitel, Kontenpflege, Konto,
    Kontoaenderung, Kontoanlage, Kontodaten, Offlinekarte, Sicherung, Zeitpunkt,
};

use crate::{Inhalt, Speicher, sortiere_karten};

impl Inhalt {
    fn konto(&self, b: &Benutzer) -> Konto {
        let statistik = self.statistik.get(&b.id).cloned().unwrap_or_default();
        Konto {
            benutzer: b.clone(),
            email: self.emails.get(&b.id).cloned().unwrap_or_default(),
            aktiv: self.kennwoerter.get(&b.id).is_none_or(|(_, a)| *a),
            muss_passwort_aendern: statistik.muss_passwort_aendern,
            bloecke: self.wahl.get(&b.id).map_or(0, Vec::len),
            streak: statistik.streak,
            gesamt_gelernt: statistik.gesamt_gelernt,
            gesamt_richtig: statistik.gesamt_richtig,
        }
    }

    fn sitzungen_beenden(&mut self, benutzer: BenutzerId) {
        self.sitzungen.retain(|_, (wer, _)| *wer != benutzer);
        let bleiben: Vec<String> = self.sitzungen.keys().cloned().collect();
        self.sitzungsdaten.retain(|hash, _| bleiben.contains(hash));
    }
}

impl Kontenpflege for Speicher {
    async fn konten(&self) -> Ergebnis<Vec<Konto>> {
        let i = self.sperren()?;
        let mut liste: Vec<Konto> = i.benutzer.values().map(|b| i.konto(b)).collect();
        liste.sort_by(|a, b| {
            (&a.benutzer.benutzername, a.benutzer.id)
                .cmp(&(&b.benutzer.benutzername, b.benutzer.id))
        });
        Ok(liste)
    }

    async fn konto_mit_statistik(&self, id: BenutzerId) -> Ergebnis<Option<Konto>> {
        let i = self.sperren()?;
        Ok(i.benutzer.get(&id).map(|b| i.konto(b)))
    }

    async fn benutzername_vergeben(&self, name: &str) -> Ergebnis<bool> {
        Ok(self
            .sperren()?
            .benutzer
            .values()
            .any(|b| b.benutzername == name))
    }

    async fn konto_anlegen(&self, d: &Kontodaten, _jetzt: Zeitpunkt) -> Ergebnis<Kontoanlage> {
        let mut i = self.sperren()?;
        if i.benutzer
            .values()
            .any(|b| b.benutzername == d.benutzername)
        {
            return Ok(Kontoanlage::NameVergeben);
        }
        let id = BenutzerId::from_trusted(i.nummer());
        i.benutzer.insert(
            id,
            Benutzer {
                id,
                benutzername: d.benutzername.clone(),
                vorname: d.vorname.clone(),
                nachname: d.nachname.clone(),
                ist_mitarbeiter: d.mitarbeiter,
            },
        );
        i.kennwoerter.insert(id, (d.kennwort_hash.clone(), true));
        i.emails.insert(id, d.email.clone());
        i.statistik(id).muss_passwort_aendern = true;
        Ok(Kontoanlage::Angelegt(id))
    }

    async fn konto_aendern(&self, id: BenutzerId, a: &Kontoaenderung) -> Ergebnis<bool> {
        let mut i = self.sperren()?;
        let Some(b) = i.benutzer.get_mut(&id) else {
            return Ok(false);
        };
        b.vorname.clone_from(&a.vorname);
        b.nachname.clone_from(&a.nachname);
        b.ist_mitarbeiter = a.mitarbeiter;
        i.emails.insert(id, a.email.clone());
        let hash = match &a.kennwort_hash {
            Some(h) => h.clone(),
            None => i
                .kennwoerter
                .get(&id)
                .map(|(h, _)| h.clone())
                .unwrap_or_default(),
        };
        i.kennwoerter.insert(id, (hash, a.aktiv));
        if a.kennwort_hash.is_some() {
            i.statistik(id).muss_passwort_aendern = true;
            i.sitzungen_beenden(id);
        }
        Ok(true)
    }

    async fn konto_loeschen(&self, id: BenutzerId) -> Ergebnis<bool> {
        let mut i = self.sperren()?;
        if i.benutzer.remove(&id).is_none() {
            return Ok(false);
        }
        i.sitzungen_beenden(id);
        i.kennwoerter.remove(&id);
        i.emails.remove(&id);
        i.letzte_anmeldung.remove(&id);
        i.statistik.remove(&id);
        i.wahl.remove(&id);
        i.staende.retain(|(b, _), _| *b != id);
        i.ergebnisse.retain(|(b, _)| *b != id);
        i.tage.retain(|(b, _, _), _| *b != id);
        i.tests.retain(|_, t| t.benutzer != id);
        Ok(true)
    }
}

impl Sicherung for Speicher {
    async fn sicherungsinhalt(&self) -> Ergebnis<Vec<Exportbuch>> {
        let i = self.sperren()?;
        let mut buecher: Vec<_> = i.lehrwerke.values().collect();
        buecher.sort_by(|a, b| (&a.name, &a.band, a.id).cmp(&(&b.name, &b.band, b.id)));
        let mut liste = Vec::new();
        for buch in buecher {
            let mut einheiten: Vec<_> = i
                .einheiten
                .values()
                .filter(|e| e.lehrwerk == buch.id)
                .collect();
            einheiten.sort_by(|a, b| {
                (a.reihenfolge, &a.name, a.id).cmp(&(b.reihenfolge, &b.name, b.id))
            });
            let kapitel = einheiten
                .into_iter()
                .map(|e| {
                    let mut bloecke: Vec<_> = i
                        .bloecke
                        .values()
                        .filter(|b| b.einheit == Some(e.id))
                        .collect();
                    bloecke.sort_by(|a, b| (&a.name, a.id).cmp(&(&b.name, b.id)));
                    Exportkapitel {
                        name: e.name.clone(),
                        beschreibung: i.kapiteltexte.get(&e.id).cloned().unwrap_or_default(),
                        bloecke: bloecke
                            .into_iter()
                            .map(|b| {
                                let mut karten: Vec<_> = i
                                    .karten
                                    .values()
                                    .filter(|k| k.lernblock == b.id)
                                    .cloned()
                                    .collect();
                                sortiere_karten(&mut karten);
                                Exportblock {
                                    name: b.name.clone(),
                                    beschreibung: b.beschreibung.clone(),
                                    bidirektional: b.bidirektional,
                                    feld_konfiguration: i
                                        .blockfelder
                                        .get(&b.id)
                                        .cloned()
                                        .unwrap_or_else(|| "{}".into()),
                                    karten: karten
                                        .into_iter()
                                        .map(|k| {
                                            let rest = i.offline.get(&k.id).cloned();
                                            Offlinekarte {
                                                id: k.id,
                                                lernblock: k.lernblock,
                                                begriff: k.begriff,
                                                definition: k.definition,
                                                beispiele: k.beispiele,
                                                zusatz_label: k.zusatz_label,
                                                zusatz_wert: k.zusatz_wert,
                                                beispiel_json: rest.as_ref().map_or_else(
                                                    || "{}".into(),
                                                    |r| r.beispiel_json.clone(),
                                                ),
                                                zusatz_json: rest.as_ref().map_or_else(
                                                    || "{}".into(),
                                                    |r| r.zusatz_json.clone(),
                                                ),
                                                tags: rest.as_ref().map_or_else(
                                                    || "[]".into(),
                                                    |r| r.tags.clone(),
                                                ),
                                                seite: rest.map(|r| r.seite).unwrap_or_default(),
                                            }
                                        })
                                        .collect(),
                                }
                            })
                            .collect(),
                    }
                })
                .collect();
            liste.push(Exportbuch {
                name: buch.name.clone(),
                band: buch.band.clone(),
                verlag: i.verlage.get(&buch.id).cloned().unwrap_or_default(),
                sprachen: i
                    .sprachen
                    .get(&buch.id)
                    .cloned()
                    .unwrap_or_else(|| "[]".into()),
                schulfach: buch
                    .schulfach
                    .and_then(|s| i.schulfaecher.get(&s))
                    .map(|s| s.name.clone()),
                jahrgangsstufe: buch
                    .jahrgangsstufe
                    .and_then(|s| i.jahrgangsstufen.get(&s))
                    .map(|s| s.stufe),
                kapitel,
            });
        }
        Ok(liste)
    }
}
