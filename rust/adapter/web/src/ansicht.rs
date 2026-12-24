//! Aufbereitete Werte für Vorlagen, die mehrere Seiten teilen (Welle 5): die Blockzeile der
//! Startseite (`_blockzeile.html`) und die Kennzahlen von `_erstversuch.html` und
//! `_kartenzustand.html`. Askama rechnet nicht; was Django mit `widthratio` oder Properties
//! ausrechnet, steht hier.

use karteikarten_domain::anwendung::auswertung::Blockzeile as Zeile;
use karteikarten_domain::statistik::{Auswertung, Blockzustand, Marke, Summe, quote};

/// CSS-Klasse der Fachmarke (`karteikarten.css`, `fachfarbe-0` … `fachfarbe-5`, `fachfarbe-leer`)
/// statt `style="background: …; color: …"`.
pub fn fachklasse(marke: &Marke) -> &'static str {
    match marke.farbe {
        "#DBEAFE" => "fachfarbe-0",
        "#FCE7F3" => "fachfarbe-1",
        "#DCFCE7" => "fachfarbe-2",
        "#FEF3C7" => "fachfarbe-3",
        "#EDE9FE" => "fachfarbe-4",
        "#CFFAFE" => "fachfarbe-5",
        _ => "fachfarbe-leer",
    }
}

/// Eine Zeile der Blockliste (`teile/blockzeile.html`).
pub struct Blockzeile {
    pub ziel: String,
    pub fachklasse: &'static str,
    pub kuerzel: String,
    /// `faellig`, `wartet` oder `leer`.
    pub zustand: &'static str,
    pub titel: String,
    /// Lehrwerk der Einheit (`lehrwerk_unit.lehrwerk`), sonst nichts.
    pub buch: Option<String>,
    pub name: String,
    pub anzahl: usize,
    pub faellig: usize,
    pub ring_versatz: i64,
    pub tage: i64,
}

impl Blockzeile {
    pub fn aus(z: &Zeile, ziel: String) -> Self {
        let (zustand, ring_versatz, tage) = match z.zustand {
            Blockzustand::Faellig { ring_versatz, .. } => ("faellig", ring_versatz, 0),
            Blockzustand::Leer => ("leer", 0, 0),
            Blockzustand::Wartet { tage } => ("wartet", 0, tage),
        };
        Self {
            ziel,
            fachklasse: fachklasse(&z.marke),
            kuerzel: z.marke.kuerzel.clone(),
            zustand,
            titel: z.zustand.titel(),
            buch: z.block.einordnung.lehrwerk.as_ref().map(|l| l.anzeige()),
            name: z.block.block.name.clone(),
            anzahl: z.anzahl,
            faellig: z.faellig,
            ring_versatz,
            tage,
        }
    }
}

/// Die Kennzahlen einer Kartenmenge für `teile/erstversuch.html` und `teile/kartenzustand.html`.
#[derive(Debug, Clone, Default)]
pub struct Kennzahlen {
    pub anzahl_karten: usize,
    pub erstversuch_richtig: usize,
    pub erstversuch_gesamt: usize,
    pub erstversuch_quote: i64,
    pub sitzt: usize,
    pub in_arbeit: usize,
    pub nie_geuebt: usize,
    pub faellig: usize,
    /// `{% widthratio sitzt anzahl_karten 100 %}` usw.
    pub anteil_sitzt: i64,
    pub anteil_arbeit: i64,
    pub anteil_neu: i64,
}

impl Kennzahlen {
    fn neu(
        anzahl_karten: usize,
        (erstversuch_richtig, erstversuch_gesamt, erstversuch_quote): (usize, usize, i64),
        (sitzt, in_arbeit, nie_geuebt, faellig): (usize, usize, usize, usize),
    ) -> Self {
        Self {
            anzahl_karten,
            erstversuch_richtig,
            erstversuch_gesamt,
            erstversuch_quote: erstversuch_quote.clamp(0, 100),
            sitzt,
            in_arbeit,
            nie_geuebt,
            faellig,
            anteil_sitzt: quote(sitzt, anzahl_karten).clamp(0, 100),
            anteil_arbeit: quote(in_arbeit, anzahl_karten).clamp(0, 100),
            anteil_neu: quote(nie_geuebt, anzahl_karten).clamp(0, 100),
        }
    }

    pub fn aus_summe(s: &Summe) -> Self {
        Self::neu(
            s.anzahl_karten,
            (
                s.erstversuch_richtig,
                s.erstversuch_gesamt,
                s.erstversuch_quote,
            ),
            (s.sitzt, s.in_arbeit, s.nie_geuebt, s.faellig),
        )
    }

    pub fn aus_auswertung(a: &Auswertung) -> Self {
        let z = &a.zustand;
        Self::neu(
            a.anzahl_karten,
            (
                a.erstversuch_richtig,
                a.erstversuch_gesamt,
                a.erstversuch_quote,
            ),
            (z.sitzt, z.in_arbeit, z.nie_geuebt, z.faellig),
        )
    }

    /// Farbe der Quote: ab 70 grün, ab 40 gelb, sonst rot.
    pub fn quotenfarbe(&self) -> &'static str {
        if self.erstversuch_quote >= 70 {
            "text-success"
        } else if self.erstversuch_quote >= 40 {
            "text-warning"
        } else {
            "text-danger"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anteile_wie_widthratio() {
        let k = Kennzahlen::neu(3, (1, 2, 50), (1, 1, 1, 0));
        assert_eq!(
            (k.anteil_sitzt, k.anteil_arbeit, k.anteil_neu),
            (33, 33, 33)
        );
        assert_eq!(k.quotenfarbe(), "text-warning");
        assert_eq!(Kennzahlen::neu(0, (0, 0, 0), (0, 0, 0, 0)).anteil_sitzt, 0);
    }
}
