#!/usr/bin/env bash
# Schichtregeln aus den Abhängigkeiten (L2-rust-hex „Gate“): Der Compiler erzwingt die Richtung nur,
# wenn die Cargo.toml sie hergeben. Dieses Skript schlägt fehl, sobald ein Paket etwas führt,
# das es nicht kennen darf (nur normale Abhängigkeiten, keine dev-dependencies).
# Vorlage: SwimManager rust/scripts/arch.sh.
set -euo pipefail
cd "$(dirname "$0")/.."

fehler=0

# verboten <paket> <abhängigkeit>...
verboten() {
    local paket=$1
    shift
    local deps
    if ! deps=$(cargo tree -p "$paket" -e normal --prefix none 2>/dev/null | awk '{print $1}' | sort -u); then
        echo "FEHLER: cargo tree -p $paket scheitert (Paket fehlt?)"
        fehler=1
        return
    fi
    for dep in "$@"; do
        if grep -qx -- "$dep" <<<"$deps"; then
            echo "VERLETZT: $paket darf $dep nicht (auch nicht mittelbar) kennen"
            fehler=1
        fi
    done
}

# Namensschema: adapter/<Port-Gruppe>-<Technologie>. Echte Adapter sprechen mit der Außenwelt,
# Attrappen (Speicher, Test-Umwelt) gibt es nur für Tests und die Demo. Neue Adapter kommen hier
# dazu (web und umwelt-system in Welle 3).
ECHT="karteikarten-db-sqlite karteikarten-web karteikarten-umwelt-system"
ATTRAPPEN="karteikarten-db-memory karteikarten-umwelt-test"
ADAPTER="$ECHT $ATTRAPPEN"

# Jedes Verzeichnis unter adapter/ muss in einer Liste stehen, sonst gälten die Regeln nicht.
for verzeichnis in adapter/*/; do
    name="karteikarten-$(basename "$verzeichnis")"
    if ! grep -qw -- "$name" <<<"$ADAPTER"; then
        echo "VERLETZT: $name fehlt in ECHT oder ATTRAPPEN von scripts/arch.sh"
        fehler=1
    fi
done

# shellcheck disable=SC2086
verboten karteikarten-domain sqlx axum tokio cucumber $ADAPTER

# Kein Adapter kennt einen anderen.
for a in $ADAPTER; do
    andere=""
    for b in $ADAPTER; do
        [ "$a" = "$b" ] && continue
        andere="$andere $b"
    done
    # shellcheck disable=SC2086
    verboten "$a" $andere
done

# Die Attrappen kennen weder Datenbank noch HTTP.
verboten karteikarten-db-memory sqlx axum
verboten karteikarten-umwelt-test sqlx axum

# Das Produktions-Binary (ohne Feature demo) darf keine Attrappe enthalten.
# shellcheck disable=SC2086
verboten karteikarten $ATTRAPPEN cucumber

if [ "$fehler" -ne 0 ]; then
    exit 1
fi
echo "arch: Schichtregeln eingehalten"
