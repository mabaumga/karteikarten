#!/usr/bin/env bash
# HTTP-Szenarien (features/http/) gegen die Rust-Fassung: baut das Programm, legt eine
# Wegwerf-SQLite-Datei aus dem Schema-Abzug an, startet den Server auf einem freien Port und lässt
# pytest über KK_BASIS_URL/KK_DATENBANK_URL mit der Saat saat_rust:RustTestdaten laufen.
# Szenarien mit @nur_django (Django-Admin, keine CSP, Versionsnummer 1.x) laufen nicht.
#
#   rust/scripts/http-szenarien.sh                 # die Dateien der fertigen Wellen
#   rust/scripts/http-szenarien.sh test_sync.py    # einzelne Dateien aus tests/bdd/http/
#   rust/scripts/http-szenarien.sh 'test_lernen.py:antwort'   # nur Szenarien zum Ausdruck (-k)
set -euo pipefail
rust="$(cd "$(dirname "$0")/.." && pwd)"
wurzel="$(cd "$rust/.." && pwd)"
python="${PYTHON:-$wurzel/.venv/bin/python}"
export PATH="$HOME/.cargo/bin:$PATH"

# Fertige Wellen: W3 (KK-34), W4 (KK-35). Aus Dateien, die mehrere Wellen betreffen, laufen nur
# die Szenarien zum Ausdruck nach dem Doppelpunkt (pytest -k): die Seite /lernen/offline/ und die
# Lernseiten kommen mit Welle 5; aus W5 (KK-36) die fertigen Pakete.
dateien=("$@")
if [ ${#dateien[@]} -eq 0 ]; then
    dateien=(
        test_oeffentlich.py test_anmeldung.py test_rollen.py test_sicherheit.py
        test_startseite.py test_uebungssets.py
        "test_sync.py:not offlinelernen"
        "test_lernen.py:(antwort and not tipp and not multiple_choice) or leitnerintervalle"
    )
fi

cargo build --quiet --manifest-path "$rust/Cargo.toml" -p karteikarten
ziel="${CARGO_TARGET_DIR:-$rust/target}/debug/karteikarten"

tmp="$(mktemp -d)"
server=""
aufraeumen() {
    if [ -n "$server" ]; then kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; fi
    rm -rf "$tmp"
}
trap aufraeumen EXIT

"$python" - "$tmp/db.sqlite3" "$rust/adapter/db-sqlite/schema/django.sql" <<'PY'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
db.executescript(open(sys.argv[2], encoding="utf-8").read())
db.commit()
PY
port="$("$python" -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')"

env -i PATH="$PATH" HOME="$HOME" \
    KK_DATENBANK_URL="sqlite://$tmp/db.sqlite3" KK_ADRESSE="127.0.0.1:$port" \
    KK_HINTER_PROXY=nein KK_GEHEIMNIS=szenario-geheimnis-nur-fuer-tests \
    "$ziel" > "$tmp/anwendung.log" 2>&1 &
server=$!
for _ in $(seq 100); do
    if "$python" -c "import urllib.request,sys; urllib.request.urlopen('http://127.0.0.1:$port/health/', timeout=1)" 2>/dev/null; then
        break
    fi
    kill -0 "$server" 2>/dev/null || { cat "$tmp/anwendung.log"; exit 1; }
    sleep 0.1
done

# Ganze Dateien in einem Lauf, Dateien mit Ausdruck je für sich.
ganz=()
teile=()
for d in "${dateien[@]}"; do
    if [[ "$d" == *:* ]]; then teile+=("$d"); else ganz+=("tests/bdd/http/$d"); fi
done
cd "$wurzel"
status=0
lauf() {
    KK_BASIS_URL="http://127.0.0.1:$port" KK_DATENBANK_URL="sqlite:///$tmp/db.sqlite3" \
        KK_SAAT=saat_rust:RustTestdaten PYTHONPATH="$rust/tests/szenarien/http" \
        "$python" -m pytest "$@" -p no:cacheprovider -q -m "not nur_django" \
        -W ignore::pytest.PytestUnknownMarkWarning || status=$?
}
if [ ${#ganz[@]} -gt 0 ]; then lauf "${ganz[@]}"; fi
for t in ${teile[@]+"${teile[@]}"}; do lauf "tests/bdd/http/${t%%:*}" -k "${t#*:}"; done
if [ "$status" -ne 0 ]; then
    echo "== Protokoll der Anwendung (Ende)"; tail -30 "$tmp/anwendung.log"
fi
exit "$status"
