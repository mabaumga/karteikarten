# Entscheidungen beim Bau der Rust-Fassung

Was der Bauplan offen ließ und beim Bauen entschieden wurde, mit Messung und Grund. Größere
Entscheidungen bleiben ADRs (`docs/adr/`); hier stehen die der Umsetzung.

## E1: `sqlx::query!` mit Cache gegen den Schema-Abzug (W2, KK-33, 24.12.2026)

**Entscheidung:** Alle Abfragen des SQLite-Adapters laufen über `sqlx::query!` / `query_as!` /
`query_scalar!`. Der Cache liegt in `rust/adapter/db-sqlite/.sqlx` und entsteht mit
`rust/scripts/sqlx-cache.sh` aus `schema/django.sql` (Abzug) und `schema/rs.sql`. Gebaut wird ohne
Datenbank: Ist `DATABASE_URL` nicht gesetzt, lesen die Makros den Cache.

**Gemessen** (Probe mit drei typischen Abfragen, eigenes Build-Verzeichnis, sonst nichts lief):

| Größe | Laufzeit-SQL (`query` + `bind`) | `query!` |
|---|---|---|
| Bau frisch | 14,6 s | 18,9 s (+4,3 s für `sqlx-macros`) |
| Bau nach Änderung einer Datei | 0,6 bis 1,3 s | 0,3 s (aus dem Cache) |
| Cache zweimal erzeugt (Datei mit Daten, frische Datei) | – | gleiche Prüfsumme, also stabil |
| Fehler beim Bau gefunden | keiner | Spalten `date`/`datetime` des Django-Schemas ohne Typzuordnung (mit Feature `chrono` gelöst); Nullbarkeit aus `LEFT JOIN` richtig erkannt |

**Warum:** Django besitzt das Schema bis zum Umschalten. Ändert es sich (neue Migration, Wächter
`tests/schema_waechter.rs`), prüft der neu erzeugte Cache jede Abfrage gegen das neue Schema beim
Bauen; Laufzeit-SQL fiele erst in den Vertragstests auf, und nur für die Fälle, die es gibt. Der Preis
(4 s beim frischen Bau, ein Skript) ist klein; der Cache war stabil, damit gilt die Empfehlung des
Bauplans.

**Folgen und Regeln:**

- Mengen gehen als JSON-Liste an `json_each(?)` (SQLite kann keine Felder binden).
- Zeitpunkte werden als Text im Django-Format gebunden (`django_zeit`: ohne Bruchteil bei 0 µs,
  sonst sechs Stellen), gelesen über die Zuordnung von `chrono`.
- Ändert sich eine Abfrage oder das Schema: `rust/scripts/sqlx-cache.sh`, dann den Cache mit
  committen. `sqlx-cli` wird dafür nicht gebraucht (die Makros schreiben selbst mit
  `SQLX_OFFLINE_DIR`); die auf dem Desktop installierte `sqlx-cli` 0.9.1 kennt SQLite nicht.
- Das Make-Ziel `rust-sqlx-cache` meldet noch „nichts zu tun“; es auf das Skript zeigen zu lassen
  ändert das `Makefile` außerhalb von `rust/` und wartet auf Rücksprache.

## E2: Eigene Tabellen idempotent beim Start, ohne `sqlx migrate` (W2)

`sqlx migrate` legt `_sqlx_migrations` an, also eine Tabelle ohne Präfix `rs_`. Deshalb führt
`Sqlite::oeffnen` bei jedem Start `schema/rs.sql` aus (`CREATE TABLE IF NOT EXISTS`). Ändert sich eine
eigene Tabelle später, bekommt sie dort eine eigene, wiederholbare Anweisung.

`rs_sitzung.benutzer_id` verweist mit `ON DELETE CASCADE` auf `auth_user`: Django schaltet in SQLite
die Fremdschlüssel ein; ohne Kaskade könnte die Django-Fassung auf dem Rückweg kein Konto löschen,
das noch eine Rust-Sitzung hat.

## E3: Transaktionen mit `BEGIN IMMEDIATE` (W2)

Jede schreibende Port-Methode ist eine Transaktion. SQLite hebt eine mit `BEGIN` begonnene
Lesetransaktion erst beim ersten Schreiben zur Schreibsperre an; treffen zwei solche aufeinander,
scheitert eine sofort mit „database is locked“, ohne die Wartezeit (`busy_timeout`) zu nutzen.
`BEGIN IMMEDIATE` nimmt die Sperre gleich und wartet sonst.

## E4: Django kaskadiert, das Schema nicht (W2)

Das Django-Schema hat keine Kaskaden in der Datenbank (`DEFERRABLE INITIALLY DEFERRED`, ohne
`ON DELETE`). Wo Django beim Löschen abhängige Zeilen mitnimmt, löscht der Adapter sie ausdrücklich
in derselben Transaktion (bisher: Test samt `karteikarten_test_karten`). Für die Verwaltung (W5) gilt
dasselbe bei Block, Karte, Buch, Kapitel und Konto.
