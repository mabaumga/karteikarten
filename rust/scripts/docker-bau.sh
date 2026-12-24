#!/usr/bin/env bash
# Baut das Image (Dockerfile und .dockerignore an der Wurzel, Kontext Wurzel des Repos).
# Etikett: ghcr.io/mabaumga/karteikarten:rust-<version>-probe (IMAGE ersetzt es). Das Etikett fällt
# mit keinem Etikett von deploy-lokal.sh (latest, lokal-<sha>, vX.Y.Z) zusammen und wird nie
# gepusht; ausgerollt wird nur über ship.sh (rust/docs/betrieb.md, „Release-Weg“).
#
#   rust/scripts/docker-bau.sh            # baut, letzte Zeile ist das Etikett
#
# Das Chassis ist privat: das Token kommt aus `gh auth token` als BuildKit-Secret `gh_token`.
set -euo pipefail
rust="$(cd "$(dirname "$0")/.." && pwd)"
wurzel="$(cd "$rust/.." && pwd)"
version="$(sed -n '/^\[workspace.package\]/,/^\[/s/^version = "\(.*\)"/\1/p' "$rust/Cargo.toml")"
toolchain="$(sed -n 's/^channel *= *"\(.*\)"/\1/p' "$rust/rust-toolchain.toml")"
chef="$(sed -n 's/^CARGO_CHEF_VERSION=//p' "$rust/werkzeuge.env")"
etikett="${IMAGE:-ghcr.io/mabaumga/karteikarten:rust-$version-probe}"
GH_TOKEN="$(gh auth token 2>/dev/null)" || { echo "docker-bau: 'gh auth token' liefert nichts (gh auth login)" >&2; exit 1; }
export GH_TOKEN
DOCKER_BUILDKIT=1 docker build -f "$wurzel/Dockerfile" \
    --secret id=gh_token,env=GH_TOKEN \
    --build-arg RUST_TOOLCHAIN="$toolchain" --build-arg CARGO_CHEF_VERSION="$chef" \
    --build-arg VERSION="$version" \
    --build-arg GIT_SHA="$(git -C "$wurzel" rev-parse --short HEAD)" \
    --build-arg BUILD_TIMESTAMP="$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
    -t "$etikett" "$wurzel" >&2
echo "$etikett"
