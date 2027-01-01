//! Rechenregeln der Auswertung (`services/statistik.py`, Startseite in `views.py`).
//!
//! Die aussagekräftigste Zahl ist die **Erstversuchsquote**: der Anteil der Karten, die beim
//! allerersten Mal richtig beantwortet wurden. Prozente rundet Python mit `round()`, also auf die
//! gerade Zahl bei genau ,5 (12,5 → 12); das gilt hier ebenso.

use std::collections::{BTreeMap, HashMap, HashSet};

use chrono::{Days, NaiveDate};

use crate::id::KarteId;
use crate::leitner::{Kartenstand, Stufe};
use crate::lernstoff::Karte;
use crate::ports::{Lernergebnis, Tagesstatistik, Zeitpunkt};

/// Anzahl Tage im Verlauf eines Blocks.
pub const VERLAUF_TAGE: u64 = 7;
/// Anzahl Problemkarten in der Auswertung.
pub const PROBLEMKARTEN: usize = 5;
/// Umfang des Fortschrittsrings (2·π·r bei r = 21), wie `RING_UMFANG`.
pub const RING_UMFANG: i64 = 132;

/// Python-`round()` auf eine ganze Zahl: kaufmännisch nur abseits von ,5, sonst zur geraden Zahl.
pub fn runden(wert: f64) -> i64 {
    // Werte sind Prozente und Ringlängen, weit innerhalb von i64.
    wert.round_ties_even() as i64
}

/// `round(teil / gesamt * 100)`, 0 bei leerer Menge (`_quote`).
pub fn quote(teil: usize, gesamt: usize) -> i64 {
    if gesamt == 0 {
        return 0;
    }
    runden(teil as f64 / gesamt as f64 * 100.0)
}

/// Die Serie nach einer richtigen Antwort (`update_streak`): gestern gelernt +1, heute schon
/// gelernt unverändert, sonst 1.
pub fn serie_nach_lernen(
    letzter_lerntag: Option<NaiveDate>,
    serie: i64,
    heute: NaiveDate,
) -> (i64, NaiveDate) {
    let neu = match letzter_lerntag {
        None => 1,
        Some(tag) if tag == heute => serie,
        Some(tag) if heute.checked_sub_days(Days::new(1)) == Some(tag) => serie + 1,
        Some(_) => 1,
    };
    (neu, heute)
}

/// Was in der Blockzeile der Startseite steht (`_blockzustand`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Blockzustand {
    /// Heute zu üben.
    Faellig {
        ring_prozent: i64,
        ring_versatz: i64,
    },
    /// Keine Karten im Block.
    Leer,
    /// Alles geschafft, wieder fällig in `tage` Tagen (mindestens 1).
    Wartet { tage: i64 },
}

impl Blockzustand {
    pub fn berechnen(
        faellig: usize,
        anzahl: usize,
        naechste_faelligkeit: Option<NaiveDate>,
        heute: NaiveDate,
    ) -> Self {
        if faellig > 0 {
            let prozent = quote(faellig, anzahl);
            return Blockzustand::Faellig {
                ring_prozent: prozent,
                ring_versatz: ring_versatz(prozent),
            };
        }
        match naechste_faelligkeit {
            None => Blockzustand::Leer,
            Some(tag) => Blockzustand::Wartet {
                tage: (tag - heute).num_days().max(1),
            },
        }
    }

    /// Der Titel der Zeile.
    pub fn titel(&self) -> String {
        match self {
            Blockzustand::Faellig { .. } => "Heute üben".into(),
            Blockzustand::Leer => "Noch keine Karten".into(),
            Blockzustand::Wartet { tage: 1 } => "Heute geschafft".into(),
            Blockzustand::Wartet { tage } => format!("In {tage} Tagen fällig"),
        }
    }
}

/// Wie weit der Ring zu ist: `round(RING_UMFANG * (1 - prozent / 100))`.
pub fn ring_versatz(prozent: i64) -> i64 {
    runden(RING_UMFANG as f64 * (1.0 - prozent as f64 / 100.0))
}

/// Kürzel und Farben der Fachmarke an einer Blockzeile (`_schulfach_marke`): fest über den Namen
/// des Schulfachs, ohne Schulfach grau mit dem Kürzel des Blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marke {
    pub kuerzel: String,
    pub farbe: &'static str,
    pub schrift: &'static str,
}

const FACHFARBEN: [(&str, &str); 6] = [
    ("#DBEAFE", "#1D4ED8"),
    ("#FCE7F3", "#9D174D"),
    ("#DCFCE7", "#166534"),
    ("#FEF3C7", "#92400E"),
    ("#EDE9FE", "#5B21B6"),
    ("#CFFAFE", "#155E75"),
];

fn kuerzel(name: &str) -> String {
    name.chars().take(2).collect::<String>().to_uppercase()
}

pub fn marke(blockname: &str, schulfach: Option<&str>) -> Marke {
    match schulfach {
        None => Marke {
            kuerzel: kuerzel(blockname),
            farbe: "#E5E7EB",
            schrift: "#374151",
        },
        Some(fach) => {
            let summe: usize = fach.bytes().map(usize::from).sum();
            let (farbe, schrift) = FACHFARBEN[summe % FACHFARBEN.len()];
            Marke {
                kuerzel: kuerzel(fach),
                farbe,
                schrift,
            }
        }
    }
}

/// Wie die Karten einer Menge stehen (`_kartenzustand`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Kartenzustand {
    /// Anzahl Karten je Stufe 1 bis 5 (ohne Stand zählt eine Karte als Stufe 1).
    pub verteilung: BTreeMap<Stufe, usize>,
    pub sitzt: usize,
    pub in_arbeit: usize,
    pub nie_geuebt: usize,
    pub faellig: usize,
}

/// Eine Karte mit den meisten falschen Antworten.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problemkarte {
    pub karte: Karte,
    pub falsch: usize,
}

/// Ein Tag im Verlauf eines Blocks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verlaufstag {
    pub datum: NaiveDate,
    pub gelernt: i64,
    pub richtig: i64,
    /// Balkenhöhe in Prozent des besten Tages.
    pub hoehe: i64,
    pub anteil_richtig: i64,
}

/// Auswertung einer Kartenmenge (`kartenmenge_fortschritt`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Auswertung {
    pub anzahl_karten: usize,
    pub erstversuch_richtig: usize,
    pub erstversuch_gesamt: usize,
    pub erstversuch_quote: i64,
    pub problemkarten: Vec<Problemkarte>,
    /// Nur für einen Block; für eine gemischte Menge leer.
    pub verlauf: Vec<Verlaufstag>,
    pub zuletzt_gelernt: Option<Zeitpunkt>,
    pub zustand: Kartenzustand,
}

/// Die erste Antwort je Karte; `ergebnisse` sind nach Zeit sortiert.
pub fn erste_antwort_je_karte(ergebnisse: &[Lernergebnis]) -> HashMap<KarteId, bool> {
    let mut erste = HashMap::new();
    for e in ergebnisse {
        erste.entry(e.karte).or_insert(e.richtig);
    }
    erste
}

/// Wie die Karten stehen. „Nie geübt“ hängt an den beantworteten Karten, nicht am Stand: Ein
/// Stand entsteht schon beim Ansehen.
pub fn kartenzustand(
    karten: &[Karte],
    staende: &[Kartenstand],
    beantwortet: &HashSet<KarteId>,
    heute: NaiveDate,
) -> Kartenzustand {
    let nach_karte: HashMap<KarteId, &Kartenstand> = staende.iter().map(|s| (s.karte, s)).collect();
    let mut zustand = Kartenzustand {
        verteilung: Stufe::ALLE.into_iter().map(|s| (s, 0)).collect(),
        ..Kartenzustand::default()
    };
    for karte in karten {
        let stand = nach_karte.get(&karte.id);
        let stufe = stand.map_or(Stufe::ERSTE, |s| s.stufe);
        *zustand.verteilung.entry(stufe).or_insert(0) += 1;
        if stand.is_none_or(|s| s.ist_faellig(heute)) {
            zustand.faellig += 1;
        }
        if !beantwortet.contains(&karte.id) {
            zustand.nie_geuebt += 1;
        } else if stufe >= Stufe::HOECHSTE {
            zustand.sitzt += 1;
        } else {
            zustand.in_arbeit += 1;
        }
    }
    zustand
}

/// Die Karten mit den meisten falschen Antworten, absteigend, höchstens fünf. Bei Gleichstand
/// die kleinere Kartennummer zuerst: Django zählt per `GROUP BY karte_id`, SQLite liefert die
/// Gruppen nach Nummer, und `Counter.most_common` sortiert stabil.
pub fn problemkarten(karten: &[Karte], ergebnisse: &[Lernergebnis]) -> Vec<Problemkarte> {
    let mut falsch: BTreeMap<KarteId, usize> = BTreeMap::new();
    for e in ergebnisse.iter().filter(|e| !e.richtig) {
        *falsch.entry(e.karte).or_insert(0) += 1;
    }
    let nach_id: HashMap<KarteId, &Karte> = karten.iter().map(|k| (k.id, k)).collect();
    let mut liste: Vec<Problemkarte> = falsch
        .into_iter()
        .filter_map(|(id, anzahl)| {
            nach_id.get(&id).map(|karte| Problemkarte {
                karte: (*karte).clone(),
                falsch: anzahl,
            })
        })
        .collect();
    liste.sort_by_key(|p| std::cmp::Reverse(p.falsch));
    liste.truncate(PROBLEMKARTEN);
    liste
}

/// Die letzten sieben Tage, Lücken als Nulltage (`_verlauf`).
pub fn verlauf(tage: &[Tagesstatistik], heute: NaiveDate) -> Vec<Verlaufstag> {
    let von = heute
        .checked_sub_days(Days::new(VERLAUF_TAGE - 1))
        .unwrap_or(heute);
    let gebucht: HashMap<NaiveDate, &Tagesstatistik> = tage.iter().map(|t| (t.datum, t)).collect();
    let mut liste: Vec<Verlaufstag> = (0..VERLAUF_TAGE)
        .filter_map(|versatz| von.checked_add_days(Days::new(versatz)))
        .map(|datum| {
            let eintrag = gebucht.get(&datum);
            Verlaufstag {
                datum,
                gelernt: eintrag.map_or(0, |e| e.gelernt),
                richtig: eintrag.map_or(0, |e| e.richtig),
                hoehe: 0,
                anteil_richtig: 0,
            }
        })
        .collect();
    let hoechst = liste.iter().map(|t| t.gelernt).max().unwrap_or(0).max(0);
    for tag in &mut liste {
        tag.hoehe = quote_i64(tag.gelernt, hoechst);
        tag.anteil_richtig = quote_i64(tag.richtig, tag.gelernt);
    }
    liste
}

fn quote_i64(teil: i64, gesamt: i64) -> i64 {
    if gesamt == 0 {
        return 0;
    }
    runden(teil as f64 / gesamt as f64 * 100.0)
}

/// Summe mehrerer Auswertungen (`_summe`), für Schulfach, Lehrwerk und gesamt.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Summe {
    pub anzahl_karten: usize,
    pub erstversuch_richtig: usize,
    pub erstversuch_gesamt: usize,
    pub erstversuch_quote: i64,
    pub sitzt: usize,
    pub in_arbeit: usize,
    pub nie_geuebt: usize,
    pub faellig: usize,
}

pub fn summe<'a>(auswertungen: impl IntoIterator<Item = &'a Auswertung>) -> Summe {
    let mut s = Summe::default();
    for a in auswertungen {
        s.anzahl_karten += a.anzahl_karten;
        s.erstversuch_richtig += a.erstversuch_richtig;
        s.erstversuch_gesamt += a.erstversuch_gesamt;
        s.sitzt += a.zustand.sitzt;
        s.in_arbeit += a.zustand.in_arbeit;
        s.nie_geuebt += a.zustand.nie_geuebt;
        s.faellig += a.zustand.faellig;
    }
    s.erstversuch_quote = quote(s.erstversuch_richtig, s.erstversuch_gesamt);
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(t: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, t).unwrap()
    }

    #[test]
    fn quote_rundet_wie_python() {
        assert_eq!(quote(1, 8), 12); // 12,5 → 12
        assert_eq!(quote(3, 8), 38); // 37,5 → 38
        assert_eq!(quote(1, 3), 33);
        assert_eq!(quote(2, 3), 67);
        assert_eq!(quote(1, 0), 0);
        assert_eq!(ring_versatz(50), 66);
        assert_eq!(ring_versatz(0), 132);
    }

    #[test]
    fn serie() {
        assert_eq!(serie_nach_lernen(None, 0, tag(24)), (1, tag(24)));
        assert_eq!(serie_nach_lernen(Some(tag(24)), 3, tag(24)), (3, tag(24)));
        assert_eq!(serie_nach_lernen(Some(tag(23)), 3, tag(24)), (4, tag(24)));
        assert_eq!(serie_nach_lernen(Some(tag(21)), 3, tag(24)), (1, tag(24)));
    }

    #[test]
    fn blockzustand_titel() {
        assert_eq!(
            Blockzustand::berechnen(1, 2, None, tag(24)).titel(),
            "Heute üben"
        );
        assert_eq!(
            Blockzustand::berechnen(0, 0, None, tag(24)).titel(),
            "Noch keine Karten"
        );
        assert_eq!(
            Blockzustand::berechnen(0, 1, Some(tag(25)), tag(24)).titel(),
            "Heute geschafft"
        );
        assert_eq!(
            Blockzustand::berechnen(0, 1, Some(tag(27)), tag(24)).titel(),
            "In 3 Tagen fällig"
        );
    }

    #[test]
    fn marke_ueber_den_namen() {
        let m = marke("Unit 1", Some("Englisch"));
        assert_eq!(m.kuerzel, "EN");
        let summe: usize = "Englisch".bytes().map(usize::from).sum();
        assert_eq!(m.farbe, FACHFARBEN[summe % 6].0);
        assert_eq!(marke("über", None).kuerzel, "ÜB");
    }
}
