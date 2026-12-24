//! Test-Umwelt: Uhr und Zufall fest, damit Szenarien und Vertragstests wiederholbar sind.
//!
//! Die Uhr steht auf einem einstellbaren Zeitpunkt; die Zeitzone des Dienstes ist hier fest
//! UTC+1 (Winterzeit Europe/Berlin), die echte Umwelt rechnet mit den Zeitzonen-Regeln. Der Zufall
//! ist ein einfacher linearer Kongruenzgenerator mit festem Startwert: gleiche Läufe, gleiche
//! Reihenfolgen.

use std::sync::Mutex;

use chrono::{Days, NaiveDate, NaiveDateTime, TimeDelta};
use karteikarten_domain::ports::{Umwelt, Zeitpunkt};

/// Versatz der Zeitzone des Dienstes zu UTC in den Tests.
const VERSATZ_STUNDEN: i64 = 1;

/// Die Umwelt der Tests.
#[derive(Debug)]
pub struct TestUmwelt {
    jetzt: Mutex<Zeitpunkt>,
    zufall: Mutex<u64>,
}

impl TestUmwelt {
    /// Uhr auf `jetzt` (UTC), Zufall mit festem Startwert.
    pub fn neu(jetzt: Zeitpunkt) -> Self {
        Self {
            jetzt: Mutex::new(jetzt),
            zufall: Mutex::new(0x2545_f491_4f6c_dd1d),
        }
    }

    /// Mittag des Tages (Ortszeit) als Uhrzeit der Tests.
    pub fn am(tag: NaiveDate) -> Self {
        let mittag = tag.and_hms_opt(12, 0, 0).unwrap_or_default();
        Self::neu(mittag - TimeDelta::hours(VERSATZ_STUNDEN))
    }

    /// Die Uhr verstellen.
    pub fn stellen(&self, jetzt: Zeitpunkt) {
        if let Ok(mut j) = self.jetzt.lock() {
            *j = jetzt;
        }
    }

    /// Die Uhr um Sekunden vorstellen (Antworten bekommen so verschiedene Zeitstempel).
    pub fn vorstellen(&self, sekunden: i64) {
        if let Ok(mut j) = self.jetzt.lock() {
            *j += TimeDelta::seconds(sekunden);
        }
    }

    fn ortszeit(&self) -> NaiveDateTime {
        self.jetzt() + TimeDelta::hours(VERSATZ_STUNDEN)
    }
}

impl Umwelt for TestUmwelt {
    fn jetzt(&self) -> Zeitpunkt {
        self.jetzt.lock().map(|j| *j).unwrap_or_default()
    }

    fn heute(&self) -> NaiveDate {
        self.ortszeit().date()
    }

    fn tagesgrenzen(&self, tag: NaiveDate) -> (Zeitpunkt, Zeitpunkt) {
        let beginn =
            tag.and_hms_opt(0, 0, 0).unwrap_or_default() - TimeDelta::hours(VERSATZ_STUNDEN);
        let ende = tag
            .checked_add_days(Days::new(1))
            .and_then(|t| t.and_hms_opt(0, 0, 0))
            .unwrap_or_default()
            - TimeDelta::hours(VERSATZ_STUNDEN);
        (beginn, ende)
    }

    fn zufallszahl(&self, grenze: usize) -> usize {
        let Ok(mut z) = self.zufall.lock() else {
            return 0;
        };
        *z = z
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let grenze = grenze.max(1) as u64;
        ((*z >> 33) % grenze) as usize
    }
}
