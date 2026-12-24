//! Test-Umwelt: Uhr und Zufall fest, damit Szenarien und Vertragstests wiederholbar sind.

pub use karteikarten_domain as domain;

/// Die Umwelt der Tests.
#[derive(Debug, Default)]
pub struct TestUmwelt {}
