#!/usr/bin/env bash
# Voller Lauf der Rust-Fassung (`make rust-szenarien`): alle Tests einschließlich der ignorierten
# (Datenbank, ab Welle 2 gegen eine Wegwerf-SQLite-Datei, kein Docker nötig). Ab Welle 3 kommen
# die HTTP-Szenarien unter features/http/ gegen das Rust-Programm dazu (scripts/http-szenarien.sh,
# KK_BASIS_URL, Saat tests/szenarien/http/saat_rust.py). Nach grünem Lauf schreibt er den Stempel für den Push-Hook.
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"

echo "== Rust: alle Tests"
cargo test --workspace --all-features
# Die ignorierten (Datenbank) stehen in den Vertragstests; das cucumber-Programm der
# Domänen-Szenarien kennt den Schalter --include-ignored nicht.
echo "== Rust: Vertragstests einschließlich der ignorierten"
cargo test -p karteikarten-szenarien --test vertraege -- --include-ignored

echo "== HTTP-Szenarien gegen das Rust-Programm (fertige Wellen)"
scripts/http-szenarien.sh

echo "== UI-Gate Stufe 1 (chassis.testing.ui_waechter) über Vorlagen, Skripte und Stile"
scripts/ui-waechter.sh

scripts/szenarien-stempel.sh schreiben
