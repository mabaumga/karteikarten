#!/usr/bin/env bash
# Einstieg für infrastruktur/scripts/deploy-lokal.sh (INFRA-468): Der Rauchtest läuft nach dem Bau
# und vor dem Laden auf den Server. Die Prüfungen stehen in rust/scripts/image_rauchtest.sh.
# Aufruf: scripts/image_rauchtest.sh <image>
set -euo pipefail
exec "$(dirname "$0")/../rust/scripts/image_rauchtest.sh" "$@"
