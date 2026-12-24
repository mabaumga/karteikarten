#!/usr/bin/env bash
# Erzeugt den Abfrage-Cache adapter/db-sqlite/.sqlx neu (Entscheidung E1, rust/docs/entscheidungen.md):
# eine Wegwerf-SQLite-Datei aus schema/django.sql und schema/rs.sql, dann prüft `cargo check` jede
# `query!`-Abfrage gegen sie und schreibt die Beschreibung nach .sqlx. Ohne sqlx-cli (deren
# Treiber-Ausstattung ist je Rechner verschieden); die Makros schreiben selbst, wenn
# SQLX_OFFLINE_DIR gesetzt ist. Danach baut alles ohne Datenbank (kein DATABASE_URL nötig).
set -euo pipefail
rust="$(cd "$(dirname "$0")/.." && pwd)"
wurzel="$(cd "$rust/.." && pwd)"
python="${PYTHON:-$wurzel/.venv/bin/python}"
export PATH="$HOME/.cargo/bin:$PATH"
schema="$rust/adapter/db-sqlite/schema"
cache="$rust/adapter/db-sqlite/.sqlx"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

"$python" - "$tmp/cache.sqlite3" "$schema/django.sql" "$schema/rs.sql" <<'PY'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
for datei in sys.argv[2:]:
    db.executescript(open(datei, encoding="utf-8").read())
db.commit()
PY

rm -rf "$cache"
mkdir -p "$cache"
# Neu übersetzen erzwingen, damit jedes Makro läuft und schreibt.
touch "$rust"/adapter/db-sqlite/src/*.rs
DATABASE_URL="sqlite:$tmp/cache.sqlite3" SQLX_OFFLINE=false SQLX_OFFLINE_DIR="$cache" \
    cargo check --manifest-path "$rust/Cargo.toml" -p karteikarten-db-sqlite --all-targets --quiet
echo "sqlx-cache: $(find "$cache" -name 'query-*.json' | wc -l) Abfragen in adapter/db-sqlite/.sqlx"
