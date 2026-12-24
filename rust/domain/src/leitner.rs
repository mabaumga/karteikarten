//! Das Leitner-System: fünf Stufen, Intervalle 1/2/4/7/14 Tage (wie `LEITNER_INTERVALLE` im
//! Code; `AGENTS.md` und `README.md` nannten früher 1/3/7/14/30, Django gilt).
//!
//! Richtig: eine Stufe weiter (höchstens 5), fällig nach dem Intervall der neuen Stufe.
//! Falsch: zurück auf Stufe 1, sofort wieder fällig. Der Lernstand gehört dem Konto
//! (`BenutzerKarteStatus`), nie dem Block oder der Karte.

use chrono::{Days, NaiveDate};

use crate::id::{BenutzerId, KarteId};

/// Eine Leitner-Stufe 1 bis 5. Immer gültig, wenn sie existiert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Stufe(u8);

impl Stufe {
    pub const ERSTE: Stufe = Stufe(1);
    pub const HOECHSTE: Stufe = Stufe(5);

    /// Alle Stufen von 1 bis 5.
    pub const ALLE: [Stufe; 5] = [Stufe(1), Stufe(2), Stufe(3), Stufe(4), Stufe(5)];

    /// Eine Stufe aus einer Zahl; `None` außerhalb von 1 bis 5.
    pub fn parse(wert: i64) -> Option<Self> {
        match wert {
            1..=5 => u8::try_from(wert).ok().map(Self),
            _ => None,
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }

    /// Die nächsthöhere Stufe, höchstens 5.
    pub fn weiter(self) -> Self {
        if self.0 < 5 { Self(self.0 + 1) } else { self }
    }

    /// Tage bis zur nächsten Wiederholung, wenn eine Karte in diese Stufe kommt.
    pub fn intervall_tage(self) -> u64 {
        match self.0 {
            1 => 1,
            2 => 2,
            3 => 4,
            4 => 7,
            _ => 14,
        }
    }
}

/// Der persönliche Stand einer Karte für ein Konto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kartenstand {
    pub benutzer: BenutzerId,
    pub karte: KarteId,
    pub stufe: Stufe,
    pub naechste_wiederholung: NaiveDate,
}

impl Kartenstand {
    /// Der Stand, den eine Karte beim ersten Ansehen bekommt: Stufe 1, heute fällig.
    pub fn neu(benutzer: BenutzerId, karte: KarteId, heute: NaiveDate) -> Self {
        Self {
            benutzer,
            karte,
            stufe: Stufe::ERSTE,
            naechste_wiederholung: heute,
        }
    }

    /// Fällig, wenn die nächste Wiederholung heute oder früher ist.
    pub fn ist_faellig(&self, heute: NaiveDate) -> bool {
        self.naechste_wiederholung <= heute
    }

    /// Der Stand nach einer Antwort.
    pub fn nach_antwort(&self, richtig: bool, heute: NaiveDate) -> Self {
        let (stufe, faellig) = if richtig {
            let stufe = self.stufe.weiter();
            let tage = Days::new(stufe.intervall_tage());
            // Ein Datum jenseits des Kalenders gibt es in der Praxis nicht; sonst bleibt es heute.
            (stufe, heute.checked_add_days(tage).unwrap_or(heute))
        } else {
            (Stufe::ERSTE, heute)
        };
        Self {
            stufe,
            naechste_wiederholung: faellig,
            ..self.clone()
        }
    }

    /// „Zurücksetzen“: Stufe bleibt, heute fällig.
    pub fn zurueckgesetzt(&self, heute: NaiveDate) -> Self {
        Self {
            naechste_wiederholung: heute,
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heute() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 24).unwrap()
    }

    fn stand(stufe: i64) -> Kartenstand {
        Kartenstand {
            stufe: Stufe::parse(stufe).unwrap(),
            ..Kartenstand::neu(
                BenutzerId::from_trusted(1),
                KarteId::from_trusted(1),
                heute(),
            )
        }
    }

    #[test]
    fn stufen_nur_von_eins_bis_fuenf() {
        assert!(Stufe::parse(0).is_none());
        assert!(Stufe::parse(6).is_none());
        assert_eq!(Stufe::parse(5), Some(Stufe::HOECHSTE));
    }

    #[test]
    fn richtig_eine_stufe_weiter_mit_intervall() {
        for (von, nach, tage) in [(1, 2, 2), (2, 3, 4), (3, 4, 7), (4, 5, 14), (5, 5, 14)] {
            let neu = stand(von).nach_antwort(true, heute());
            assert_eq!(neu.stufe.get(), nach);
            assert_eq!((neu.naechste_wiederholung - heute()).num_days(), tage);
        }
    }

    #[test]
    fn falsch_zurueck_auf_eins_und_sofort_faellig() {
        let neu = stand(4).nach_antwort(false, heute());
        assert_eq!(neu.stufe, Stufe::ERSTE);
        assert!(neu.ist_faellig(heute()));
    }
}
