//! Gemeinsames der Seiten (Welle 5): der Rahmen jeder Vorlage ([`Rahmen`], gelesen von
//! `basis.html`), die Sitzungswerte der Oberfläche ([`Sitzungsdaten`], `rs_sitzung.daten`) samt
//! Djangos Meldungen (`messages`), und die Prüfungen am Anfang jedes Handlers
//! (`login_required`, `staff_required`).
//!
//! Ein Handler sieht so aus:
//!
//! ```text
//! let a = match angemeldet(&anfrage) { Ok(a) => a, Err(r) => return r };
//! … Anwendungsfall über z.anwendung …
//! Seite::neu(&z, &anfrage, &a, "start").mit_meldungen().zeigen(|r| VorlageT { r, … }.render()).await
//! ```

use std::collections::{BTreeMap, BTreeSet};

use askama::Template;
use axum::extract::Request;
use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use karteikarten_domain::abfrage::{Leiste, Lernsitzung};
use karteikarten_domain::id::{KarteId, LernblockId};
use karteikarten_domain::ports::{Bestaende, Umwelt};
use serde_json::{Map, Value, json};

use crate::anmelden::voller_pfad;
use crate::schutz::urlencoded;
use crate::seiten::{self, html_mit_token};
use crate::{Angemeldet, Felder, Zustand};

/// Eine Meldung wie Djangos `messages`: `stufe` ist das Tag (`success`, `info`, `warning`,
/// `error`), so wie die Vorlagen es in `alert-…` einsetzen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Meldung {
    pub stufe: String,
    pub text: String,
}

/// Was `basis.html` von jeder Seite braucht.
pub struct Rahmen {
    /// Navigation zeigen (`user.is_authenticated`).
    pub angemeldet: bool,
    /// Vorname, sonst Benutzername.
    pub name: String,
    pub benutzername: String,
    pub vorname: String,
    pub nachname: String,
    pub mitarbeiter: bool,
    /// Der markierte Reiter (`aktiver_reiter`): `start`, `bloecke`, `fortschritt`, `mehr` oder leer.
    pub reiter: &'static str,
    /// CSRF-Token für Formulare.
    pub csrf: String,
    pub version: String,
    /// Die Meldungen der Sitzung, nur wenn die Seite sie zeigt (sonst bleiben sie liegen).
    pub meldungen: Vec<Meldung>,
}

impl Rahmen {
    /// Ohne Konto und Token (Fehlseiten ohne Zustand).
    pub fn leer() -> Self {
        Self {
            angemeldet: false,
            name: String::new(),
            benutzername: String::new(),
            vorname: String::new(),
            nachname: String::new(),
            mitarbeiter: false,
            reiter: "",
            csrf: String::new(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            meldungen: Vec::new(),
        }
    }
}

/// Die Sitzungswerte der Oberfläche (JSON in `rs_sitzung.daten`). Schlüssel wie die der
/// Django-Sitzung, wo es sie gab: `kartenauswahl`, `letzte_karte`, `lernsitzung`; dazu
/// `_meldungen` für Djangos `messages`.
#[derive(Debug, Clone, Default)]
pub struct Sitzungsdaten {
    werte: Map<String, Value>,
    geaendert: bool,
}

const MELDUNGEN: &str = "_meldungen";

impl Sitzungsdaten {
    pub fn lesen(text: &str) -> Self {
        let werte = match serde_json::from_str::<Value>(text) {
            Ok(Value::Object(m)) => m,
            _ => Map::new(),
        };
        Self {
            werte,
            geaendert: false,
        }
    }

    /// Aus der Anfrage (Sitzung des angemeldeten Kontos).
    pub fn von(a: &Angemeldet) -> Self {
        Self::lesen(&a.konto.daten)
    }

    pub fn wert(&self, schluessel: &str) -> Option<&Value> {
        self.werte.get(schluessel)
    }

    pub fn setzen(&mut self, schluessel: &str, wert: Value) {
        if self.werte.get(schluessel) != Some(&wert) {
            self.werte.insert(schluessel.to_string(), wert);
            self.geaendert = true;
        }
    }

    pub fn entfernen(&mut self, schluessel: &str) {
        if self.werte.remove(schluessel).is_some() {
            self.geaendert = true;
        }
    }

    /// Eine Meldung für die nächste Seite, die Meldungen zeigt (`messages.success` usw.).
    pub fn melden(&mut self, stufe: &str, text: impl Into<String>) {
        let mut liste = match self.werte.remove(MELDUNGEN) {
            Some(Value::Array(l)) => l,
            _ => Vec::new(),
        };
        liste.push(json!([stufe, text.into()]));
        self.werte
            .insert(MELDUNGEN.to_string(), Value::Array(liste));
        self.geaendert = true;
    }

    /// Die Meldungen nehmen (sie gelten danach als gezeigt).
    pub fn meldungen_nehmen(&mut self) -> Vec<Meldung> {
        let Some(Value::Array(liste)) = self.werte.remove(MELDUNGEN) else {
            return Vec::new();
        };
        self.geaendert = true;
        liste
            .into_iter()
            .filter_map(|m| {
                let stufe = m.get(0)?.as_str()?.to_string();
                let text = m.get(1)?.as_str()?.to_string();
                Some(Meldung { stufe, text })
            })
            .collect()
    }

    /// Der Lernzustand der Sitzung (Kartenauswahl, letzte Karte, Leiste).
    pub fn lernsitzung(&self) -> Lernsitzung {
        let mut s = Lernsitzung::default();
        if let Some(Value::Object(auswahl)) = self.werte.get("kartenauswahl") {
            for (block, karten) in auswahl {
                let Ok(block) = block.parse::<i64>() else {
                    continue;
                };
                let ids: BTreeSet<KarteId> = karten
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_i64)
                    .map(KarteId::from_trusted)
                    .collect();
                s.kartenauswahl
                    .insert(LernblockId::from_trusted(block), ids);
            }
        }
        s.letzte_karte = self
            .werte
            .get("letzte_karte")
            .and_then(Value::as_i64)
            .map(KarteId::from_trusted);
        if let Some(l) = self.werte.get("lernsitzung") {
            let schluessel = l.get("schluessel").and_then(Value::as_str);
            let gesamt = l
                .get("gesamt")
                .and_then(Value::as_u64)
                .and_then(|g| usize::try_from(g).ok());
            if let (Some(schluessel), Some(gesamt)) = (schluessel, gesamt) {
                s.leiste = Some(Leiste {
                    schluessel: schluessel.to_string(),
                    gesamt,
                });
            }
        }
        s
    }

    /// Den Lernzustand zurückschreiben (nur, was sich geändert hat, gilt als Änderung).
    pub fn lernsitzung_setzen(&mut self, s: &Lernsitzung) {
        let auswahl: BTreeMap<String, Vec<i64>> = s
            .kartenauswahl
            .iter()
            .map(|(b, k)| (b.get().to_string(), k.iter().map(|id| id.get()).collect()))
            .collect();
        if auswahl.is_empty() {
            self.entfernen("kartenauswahl");
        } else {
            self.setzen("kartenauswahl", json!(auswahl));
        }
        match s.letzte_karte {
            Some(k) => self.setzen("letzte_karte", json!(k.get())),
            None => self.entfernen("letzte_karte"),
        }
        match &s.leiste {
            Some(l) => self.setzen(
                "lernsitzung",
                json!({"schluessel": l.schluessel, "gesamt": l.gesamt}),
            ),
            None => self.entfernen("lernsitzung"),
        }
    }

    pub fn geaendert(&self) -> bool {
        self.geaendert
    }

    /// Schreibt die Werte, wenn sie sich geändert haben.
    pub async fn speichern<B: Bestaende, U: Umwelt>(
        &mut self,
        z: &Zustand<B, U>,
        a: &Angemeldet,
    ) -> Result<(), Response> {
        if !self.geaendert {
            return Ok(());
        }
        let text = Value::Object(self.werte.clone()).to_string();
        match z
            .anwendung
            .sitzungsdaten_speichern(&a.token_hash, &text)
            .await
        {
            Ok(()) => {
                self.geaendert = false;
                Ok(())
            }
            Err(e) => Err(seiten::fehler_500(&e)),
        }
    }
}

/// `login_required`: das Konto der Sitzung, sonst die Umleitung zur Anmeldung.
#[allow(clippy::result_large_err)]
pub fn angemeldet(anfrage: &Request) -> Result<Angemeldet, Response> {
    anfrage
        .extensions()
        .get::<Angemeldet>()
        .cloned()
        .ok_or_else(|| seiten::zur_anmeldung(&voller_pfad(anfrage)))
}

/// `staff_required`: angemeldet und Mitarbeiter, sonst Anmeldung bzw. Umleitung auf `/`.
#[allow(clippy::result_large_err)]
pub fn mitarbeiter(anfrage: &Request) -> Result<Angemeldet, Response> {
    let a = angemeldet(anfrage)?;
    if a.konto.benutzer.ist_mitarbeiter {
        Ok(a)
    } else {
        Err(seiten::umleitung("/"))
    }
}

/// Die Formularfelder der Anfrage (in der CSRF-Prüfung gelesen).
pub fn felder(anfrage: &Request) -> Felder {
    anfrage
        .extensions()
        .get::<Felder>()
        .cloned()
        .unwrap_or_default()
}

/// Die Parameter der Adresse (`request.GET`).
pub fn abfrage(anfrage: &Request) -> Felder {
    Felder(urlencoded(anfrage.uri().query().unwrap_or("").as_bytes()))
}

/// Eine Zahl wie Djangos `str.isdigit()` + `int()`: nur Ziffern, sonst `None`.
pub fn zahl(text: &str) -> Option<i64> {
    if text.is_empty() || !text.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

/// Die Nummer im Pfad an Stelle `stelle` (nach `/` getrennt), schon von `aufloesen` geprüft.
pub fn pfadnummer(anfrage: &Request, stelle: usize) -> i64 {
    anfrage
        .uri()
        .path()
        .split('/')
        .nth(stelle)
        .and_then(zahl)
        .unwrap_or_default()
}

/// Eine HTML-Seite im Rahmen. Mit [`Seite::mit_meldungen`] nimmt sie die Meldungen der
/// Sitzung und speichert die Sitzung danach.
pub struct Seite<'a, B, U> {
    z: &'a Zustand<B, U>,
    kopf: &'a HeaderMap,
    a: Option<&'a Angemeldet>,
    reiter: &'static str,
    daten: Option<Sitzungsdaten>,
    status: StatusCode,
}

impl<'a, B: Bestaende, U: Umwelt> Seite<'a, B, U> {
    pub fn neu(
        z: &'a Zustand<B, U>,
        anfrage: &'a Request,
        a: &'a Angemeldet,
        reiter: &'static str,
    ) -> Self {
        Self {
            z,
            kopf: anfrage.headers(),
            a: Some(a),
            reiter,
            daten: None,
            status: StatusCode::OK,
        }
    }

    /// Eine Seite ohne Konto (Anmeldung): keine Navigation.
    pub fn ohne_konto(z: &'a Zustand<B, U>, kopf: &'a HeaderMap) -> Self {
        Self {
            z,
            kopf,
            a: None,
            reiter: "",
            daten: None,
            status: StatusCode::OK,
        }
    }

    pub fn status(mut self, status: StatusCode) -> Self {
        self.status = status;
        self
    }

    /// Die Seite zeigt die Meldungen der Sitzung (`{% if messages %}` in der Vorlage).
    pub fn mit_meldungen(mut self) -> Self {
        if let Some(a) = self.a {
            self.daten = Some(Sitzungsdaten::von(a));
        }
        self
    }

    /// Wie [`Seite::mit_meldungen`], aber mit Sitzungswerten, die der Handler schon geändert hat.
    pub fn mit_daten(mut self, daten: Sitzungsdaten) -> Self {
        self.daten = Some(daten);
        self
    }

    /// Rendert die Vorlage mit dem Rahmen; Sitzungswerte werden vorher gespeichert.
    pub async fn zeigen(
        self,
        rendern: impl FnOnce(Rahmen) -> Result<String, askama::Error>,
    ) -> Response {
        let mut meldungen = Vec::new();
        if let (Some(mut d), Some(a)) = (self.daten, self.a) {
            meldungen = d.meldungen_nehmen();
            if let Err(r) = d.speichern(self.z, a).await {
                return r;
            }
        }
        let z = self.z;
        let a = self.a;
        let reiter = self.reiter;
        html_mit_token(z, self.kopf, self.status, |csrf| {
            rendern(rahmen_fuer(z, a, reiter, csrf, meldungen))
        })
    }
}

/// Der Rahmen für ein Konto (oder keins), ohne Sitzungswerte zu speichern (auch für die
/// Systemseiten aus dem Chassis, deren Rahmen synchron ist).
pub fn rahmen_fuer<B, U>(
    z: &Zustand<B, U>,
    a: Option<&Angemeldet>,
    reiter: &'static str,
    csrf: &str,
    meldungen: Vec<Meldung>,
) -> Rahmen {
    let b = a.map(|a| &a.konto.benutzer);
    let vorname = b.map(|b| b.vorname.clone()).unwrap_or_default();
    let benutzername = b.map(|b| b.benutzername.clone()).unwrap_or_default();
    Rahmen {
        angemeldet: a.is_some(),
        name: if vorname.is_empty() {
            benutzername.clone()
        } else {
            vorname.clone()
        },
        benutzername,
        vorname,
        nachname: b.map(|b| b.nachname.clone()).unwrap_or_default(),
        mitarbeiter: b.is_some_and(|b| b.ist_mitarbeiter),
        reiter,
        csrf: csrf.to_string(),
        version: z.einstellungen.version.clone(),
        meldungen,
    }
}

/// Eine Umleitung, nachdem die Sitzungswerte gespeichert sind (etwa mit einer Meldung).
pub async fn umleiten<B: Bestaende, U: Umwelt>(
    z: &Zustand<B, U>,
    a: &Angemeldet,
    daten: &mut Sitzungsdaten,
    ziel: &str,
) -> Response {
    if let Err(r) = daten.speichern(z, a).await {
        return r;
    }
    seiten::umleitung(ziel)
}

/// Rendert eine Vorlage ohne Rahmen (Teilstücke, die eine Seite einbindet).
pub fn teil(t: &impl Template) -> String {
    t.render().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lernsitzung_hin_und_zurueck() {
        let mut d = Sitzungsdaten::lesen("{}");
        let mut s = Lernsitzung::default();
        s.kartenauswahl.insert(
            LernblockId::from_trusted(3),
            [KarteId::from_trusted(7), KarteId::from_trusted(9)]
                .into_iter()
                .collect(),
        );
        s.letzte_karte = Some(KarteId::from_trusted(9));
        s.leiste = Some(Leiste {
            schluessel: "block-3".into(),
            gesamt: 4,
        });
        d.lernsitzung_setzen(&s);
        assert!(d.geaendert());
        let text = Value::Object(d.werte.clone()).to_string();
        assert_eq!(Sitzungsdaten::lesen(&text).lernsitzung(), s);
    }

    #[test]
    fn meldungen_werden_verbraucht() {
        let mut d = Sitzungsdaten::lesen("kaputt");
        d.melden("success", "Gespeichert");
        let text = Value::Object(d.werte.clone()).to_string();
        let mut d = Sitzungsdaten::lesen(&text);
        assert_eq!(
            d.meldungen_nehmen(),
            vec![Meldung {
                stufe: "success".into(),
                text: "Gespeichert".into()
            }]
        );
        assert!(d.meldungen_nehmen().is_empty());
    }

    #[test]
    fn zahl_wie_isdigit() {
        assert_eq!(zahl("12"), Some(12));
        assert_eq!(zahl(""), None);
        assert_eq!(zahl("-1"), None);
        assert_eq!(zahl("1a"), None);
    }
}
