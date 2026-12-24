//! Speicher-Adapter: die Bestands-Ports der Domain im Arbeitsspeicher. Nur für Tests und die
//! Demo; gibt Kopien heraus, nie Verweise. Keine Tests hier (L2-rust-hex „Tests“): Abweichungen
//! fängt ein Fall in `tests/szenarien/vertraege.rs`.

pub use karteikarten_domain as domain;

/// Der Bestand im Arbeitsspeicher.
#[derive(Debug, Default)]
pub struct Speicher {}

impl Speicher {
    pub fn neu() -> Self {
        Self::default()
    }
}
