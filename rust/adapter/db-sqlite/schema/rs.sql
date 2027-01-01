-- Eigene Tabellen der Rust-Fassung (nur Präfix rs_, ADR 0001). Das Django-Schema bleibt unberührt.
-- Idempotent: läuft bei jedem Start (`Sqlite::oeffnen`). Eine spätere Änderung bekommt eine
-- eigene Anweisung hier, nie ein ALTER an einer Django-Tabelle.

-- Sitzungen (ADR 0002): gespeichert wird nur der SHA-256 des Tokens. `daten` trägt die
-- Sitzungswerte der Oberfläche (Kartenauswahl, Leiste, letzte Karte; ab Welle 5) und endet mit
-- der Sitzung. ON DELETE CASCADE, damit Django auf dem Rückweg Konten löschen kann, obwohl
-- Zeilen hier liegen (Django schaltet Fremdschlüssel in SQLite ein).
CREATE TABLE IF NOT EXISTS rs_sitzung (
    token_hash TEXT NOT NULL PRIMARY KEY,
    benutzer_id INTEGER NOT NULL REFERENCES auth_user (id) ON DELETE CASCADE,
    ablauf TEXT NOT NULL,
    daten TEXT NOT NULL DEFAULT '{}' CHECK (json_valid(daten))
);
CREATE INDEX IF NOT EXISTS rs_sitzung_benutzer ON rs_sitzung (benutzer_id);
