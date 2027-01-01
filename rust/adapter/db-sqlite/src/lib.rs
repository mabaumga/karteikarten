//! SQLite-Adapter: die Bestands-Ports der Domain auf dem Schema der Django-Fassung (ADR 0001).
//!
//! - **Django besitzt das Schema** bis zum Umschalten. Der Adapter legt nur eigene Tabellen mit
//!   Präfix `rs_` an (`schema/rs.sql`, idempotent bei jedem Start) und ändert nie eine
//!   Django-Tabelle. Der Abzug `schema/django.sql` ist Testgrundlage und Quelle des
//!   Abfrage-Caches; der Wächter `tests/schema_waechter.rs` meldet neue Django-Migrationen.
//! - **Abfragen mit `sqlx::query!`** gegen den Cache `.sqlx` (aus dem Abzug erzeugt,
//!   `rust/scripts/sqlx-cache.sh`; Entscheidung E1 in `rust/docs/entscheidungen.md`). Mengen gehen
//!   als JSON-Liste an `json_each(?)`, weil SQLite keine Felder binden kann.
//! - **Django-Formate:** Zeitpunkte als UTC-Text `YYYY-MM-DD HH:MM:SS[.ffffff]` (wie
//!   `str(datetime)`), Tage als `YYYY-MM-DD`, Wahrheitswerte 0/1, Texte byteweise sortiert (keine
//!   Collation). Django kaskadiert Löschungen selbst, die Fremdschlüssel tun es nicht: Der Adapter
//!   löscht abhängige Zeilen ausdrücklich.
//! - **Eine Port-Methode, eine Transaktion** (`BEGIN IMMEDIATE`, damit zwei Schreiber nicht erst
//!   beim Hochstufen der Sperre scheitern).

mod einspielen;
mod konten;
mod kontenpflege;
mod lernstand;
mod lernstoff;
mod offline;
mod pflege;
mod uebungssets;

use std::str::FromStr;
use std::time::Duration;

use chrono::NaiveDateTime;
use karteikarten_domain::id::KarteId;
use karteikarten_domain::ports::{Ergebnis, Fehler, Zeitpunkt};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePool, SqlitePoolOptions};
use sqlx::{Sqlite as Treiber, Transaction};

/// Das Schema der Django-Fassung, wie `manage.py migrate` es anlegt (Abzug, nicht von Hand ändern).
pub const DJANGO_SCHEMA: &str = include_str!("../schema/django.sql");

/// Die eigenen Tabellen (`rs_`), idempotent.
pub const RS_SCHEMA: &str = include_str!("../schema/rs.sql");

/// Der Bestand in einer SQLite-Datei.
#[derive(Debug, Clone)]
pub struct Sqlite {
    pool: SqlitePool,
}

impl Sqlite {
    /// Öffnet die Datenbank der Django-Fassung (`sqlite:///pfad` oder `sqlite:pfad`) und legt die
    /// eigenen Tabellen an. Die Datei muss es geben: Der Adapter legt kein Django-Schema an.
    pub async fn oeffnen(url: &str) -> Ergebnis<Self> {
        let optionen = SqliteConnectOptions::from_str(&normalisieren(url))
            .map_err(fehler)?
            .create_if_missing(false)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(optionen)
            .await
            .map_err(fehler)?;
        let s = Self { pool };
        s.eigene_tabellen().await?;
        Ok(s)
    }

    /// Legt eine neue Datei mit dem Django-Schema und den eigenen Tabellen an (Tests, Proben).
    /// Eine vorhandene Datei am Pfad wird ersetzt.
    pub async fn neu_aus_schema(pfad: &std::path::Path) -> Ergebnis<Self> {
        let _ = std::fs::remove_file(pfad);
        let optionen = SqliteConnectOptions::new()
            .filename(pfad)
            .create_if_missing(true)
            .foreign_keys(true)
            .busy_timeout(Duration::from_secs(5));
        let pool = SqlitePoolOptions::new()
            .max_connections(4)
            .connect_with(optionen)
            .await
            .map_err(fehler)?;
        sqlx::raw_sql(DJANGO_SCHEMA)
            .execute(&pool)
            .await
            .map_err(fehler)?;
        let s = Self { pool };
        s.eigene_tabellen().await?;
        Ok(s)
    }

    async fn eigene_tabellen(&self) -> Ergebnis<()> {
        sqlx::raw_sql(RS_SCHEMA)
            .execute(&self.pool)
            .await
            .map_err(fehler)?;
        Ok(())
    }

    /// `SELECT 1` für den Health-Endpunkt.
    pub async fn erreichbar(&self) -> Ergebnis<()> {
        sqlx::query_scalar!("SELECT 1 AS eins")
            .fetch_one(&self.pool)
            .await
            .map_err(fehler)?;
        Ok(())
    }

    /// Der Pool, für Tests, die Daten ohne Port anlegen (Vertragstests).
    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    async fn schreiben(&self) -> Ergebnis<Transaction<'static, Treiber>> {
        self.pool
            .begin_with("BEGIN IMMEDIATE")
            .await
            .map_err(fehler)
    }
}

/// `sqlite:///pfad` (Schreibweise von Django und der Szenarien) wird zu `sqlite:/pfad`.
fn normalisieren(url: &str) -> String {
    match url.strip_prefix("sqlite:///") {
        Some(rest) => format!("sqlite:/{rest}"),
        None => url.to_string(),
    }
}

pub(crate) fn fehler(e: sqlx::Error) -> Fehler {
    Fehler(format!("SQLite: {e}"))
}

/// Ein Zeitpunkt im Format, das Django in SQLite schreibt (`str(datetime)` in UTC): ohne
/// Bruchteil, wenn die Mikrosekunden 0 sind, sonst mit genau sechs Stellen.
pub fn django_zeit(t: Zeitpunkt) -> String {
    if t.and_utc().timestamp_subsec_micros() == 0 {
        t.format("%Y-%m-%d %H:%M:%S").to_string()
    } else {
        t.format("%Y-%m-%d %H:%M:%S%.6f").to_string()
    }
}

/// Jetzt in UTC, für Spalten ohne fachliche Bedeutung (`erstellt_am`, `hinzugefuegt_am`).
pub(crate) fn jetzt() -> NaiveDateTime {
    chrono::Utc::now().naive_utc()
}

/// Eine Menge von Nummern als JSON-Liste für `json_each(?)`, ohne Doppelte, aufsteigend.
pub(crate) fn json_liste(ids: impl IntoIterator<Item = i64>) -> String {
    let mut v: Vec<i64> = ids.into_iter().collect();
    v.sort_unstable();
    v.dedup();
    serde_json::to_string(&v).unwrap_or_else(|_| "[]".to_string())
}

pub(crate) fn karten_json(karten: &[KarteId]) -> String {
    json_liste(karten.iter().map(|k| k.get()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn zeit_wie_django() {
        let t = NaiveDate::from_ymd_opt(2026, 12, 24)
            .and_then(|d| d.and_hms_micro_opt(9, 5, 3, 0))
            .unwrap_or_default();
        assert_eq!(django_zeit(t), "2026-12-24 09:05:03");
        let t = NaiveDate::from_ymd_opt(2026, 12, 24)
            .and_then(|d| d.and_hms_micro_opt(9, 5, 3, 120))
            .unwrap_or_default();
        assert_eq!(django_zeit(t), "2026-12-24 09:05:03.000120");
    }

    #[test]
    fn adresse_der_szenarien() {
        assert_eq!(normalisieren("sqlite:///tmp/x.db"), "sqlite:/tmp/x.db");
        assert_eq!(normalisieren("sqlite:x.db"), "sqlite:x.db");
    }

    #[test]
    fn json_liste_ohne_doppelte() {
        assert_eq!(json_liste([3, 1, 3]), "[1,3]");
        assert_eq!(json_liste([]), "[]");
    }
}
