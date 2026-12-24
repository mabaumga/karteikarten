//! Fachdomäne von karteikarten: Lernen nach Leitner mit Lernblöcken, Karten und Übungssets.
//!
//! Die Domain kennt weder Datenbank noch HTTP (L2-rust-hex); Ports beschreiben, was sie von der
//! Außenwelt braucht, Adapter setzen sie um. Verhalten der Django-Fassung gilt; Abweichungen
//! zwischen Doku und Code stehen in `rust/docs/widersprueche.md`.

pub mod abfrage;
pub mod antwortpruefung;
pub mod anwendung;
pub mod id;
pub mod leitner;
pub mod lerninhalt;
pub mod lernmodus;
pub mod lernstoff;
pub mod ports;
pub mod statistik;
