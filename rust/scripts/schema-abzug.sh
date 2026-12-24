#!/usr/bin/env bash
# Schema-Abzug der Django-Fassung (W2a, ADR 0001): `manage.py migrate` in eine Wegwerf-SQLite-Datei,
# dann das DDL aller Tabellen und Indizes nach adapter/db-sqlite/schema/django.sql und die Prüfsummen
# der Django-Migrationen nach adapter/db-sqlite/schema/migrationen.sha256. Das Schema bleibt
# Eigentum von Django; die Rust-Fassung liest es nur. Neu ausführen, wenn der Wächter
# (Test `schema_waechter` in adapter/db-sqlite) eine neue oder geänderte Migration meldet.
set -euo pipefail
rust="$(cd "$(dirname "$0")/.." && pwd)"
wurzel="$(cd "$rust/.." && pwd)"
python="${PYTHON:-$wurzel/.venv/bin/python}"
ziel="$rust/adapter/db-sqlite/schema"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

env -i PATH="$PATH" HOME="$HOME" \
    DJANGO_SETTINGS_MODULE=django_einstellungen.szenario \
    PYTHONPATH="$wurzel/src:$wurzel/tests/bdd/http" \
    KK_SZENARIO_VERZEICHNIS="$tmp" SECRET_KEY=schema-abzug DEBUG=False \
    "$python" "$wurzel/manage.py" migrate --noinput -v0

"$python" - "$tmp/db.sqlite3" "$ziel/django.sql" <<'PY'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
zeilen = db.execute(
    "SELECT type, name, sql FROM sqlite_master WHERE sql IS NOT NULL "
    "AND name NOT LIKE 'sqlite_%' ORDER BY CASE type WHEN 'table' THEN 0 ELSE 1 END, name"
).fetchall()
with open(sys.argv[2], "w", encoding="utf-8") as f:
    f.write("-- Schema-Abzug der Django-Fassung (rust/scripts/schema-abzug.sh). Nicht von Hand ändern.\n")
    for _, _, sql in zeilen:
        f.write(sql.strip() + ";\n")
PY

(cd "$wurzel/src/karteikarten/migrations" && sha256sum 0*.py) > "$ziel/migrationen.sha256"
echo "Schema-Abzug: $(grep -c '^CREATE TABLE' "$ziel/django.sql") Tabellen, $(wc -l < "$ziel/migrationen.sha256") Migrationen"
