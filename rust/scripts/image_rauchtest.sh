#!/usr/bin/env bash
# Rauchtest für das gebaute Image der Rust-Fassung (L2-rust-dod „Image“). Prüft:
#   1. ohne KK_DATENBANK_URL bricht der Dienst ab (kein stiller Start, kein Speicher-Adapter im Image),
#   2. mit einer Wegwerf-SQLite-Datei (Django-Schema aus dem Abzug) wird der Docker-HEALTHCHECK
#      „healthy“, /health/ antwortet 200 mit der Version des Image-Labels,
#   3. der Prozess läuft nicht als root, die Sicherheits-Header sind gesetzt, die Logdatei entsteht.
# Aufruf: rust/scripts/image_rauchtest.sh <image>     (docker; keine Produktionsdaten)
set -euo pipefail
image="${1:?Aufruf: image_rauchtest.sh <image>}"
rust="$(cd "$(dirname "$0")/.." && pwd)"
suffix="$$"
dienst="kk-rauch-$suffix"
tmp="$(mktemp -d "${TMPDIR:-/tmp}/kk-rauch-XXXXXX")"

aufraeumen() {
    docker rm -f "$dienst" >/dev/null 2>&1 || true
    # Was der Dienst als 10001 angelegt hat (Logs, Sicherungen), entfernt ein Wegwerf-Container.
    docker run --rm -v "$tmp:/d" debian:bookworm-slim rm -rf /d/logs /d/backup >/dev/null 2>&1 || true
    rm -rf "$tmp"
}
trap aufraeumen EXIT
fehler() { echo "RAUCHTEST FEHLGESCHLAGEN: $*" >&2; docker logs "$dienst" 2>&1 | tail -20 >&2 || true; exit 1; }

# 1. Ohne Datenbank startet der Dienst nicht.
if docker run --rm "$image" >/dev/null 2>&1; then
    fehler "Dienst startet ohne KK_DATENBANK_URL (Speicher-Adapter im Image?)"
fi
echo "ok: ohne Datenbank bricht der Dienst ab"

# 2. Wegwerf-Datei mit dem Django-Schema; der Dienst läuft als 10001 und braucht Schreibrecht.
python3 - "$tmp/db.sqlite3" "$rust/adapter/db-sqlite/schema/django.sql" <<'PY'
import sqlite3, sys
db = sqlite3.connect(sys.argv[1])
db.executescript(open(sys.argv[2], encoding="utf-8").read())
db.commit()
PY
chmod 0777 "$tmp"
chmod 0666 "$tmp/db.sqlite3"
docker run -d --name "$dienst" -v "$tmp:/app/data" \
    -e KK_DATENBANK_URL=sqlite:///app/data/db.sqlite3 -e KK_GEHEIMNIS=rauchtest-wegwerf \
    -e KK_HINTER_PROXY=nein "$image" >/dev/null

status=""
for _ in $(seq 1 40); do
    status="$(docker inspect -f '{{.State.Health.Status}}' "$dienst" 2>/dev/null || true)"
    [ "$status" = "healthy" ] && break
    [ "$(docker inspect -f '{{.State.Running}}' "$dienst")" = "true" ] || fehler "Dienst läuft nicht mehr"
    sleep 1
done
[ "$status" = "healthy" ] || fehler "HEALTHCHECK wurde nicht healthy (Stand: $status)"
echo "ok: HEALTHCHECK healthy"

ip="$(docker inspect -f '{{range .NetworkSettings.Networks}}{{.IPAddress}}{{end}}' "$dienst")"
holen() { docker run --rm curlimages/curl:8.11.1 -si "http://$ip:8000$1" 2>/dev/null || true; }
gesund="$(holen /health/)"
echo "$gesund" | head -1 | grep -q ' 200' || fehler "/health/ nicht 200"
label="$(docker inspect -f '{{index .Config.Labels "org.opencontainers.image.version"}}' "$image")"
echo "$gesund" | grep -q "\"version\":\"$label\"" || fehler "/health/ meldet nicht die Version $label"
echo "ok: /health/ 200, Version $label"

# 3. Nicht root, Header, Logdatei.
uid="$(docker inspect -f '{{.Config.User}}' "$image")"
[ -n "$uid" ] && [ "$uid" != "0" ] && [ "$uid" != "root" ] || fehler "Image läuft als root"
[ "$(stat -c %u "$tmp/logs/karteikarten.log" 2>/dev/null)" = "$uid" ] || fehler "Logdatei fehlt oder gehört nicht $uid"
grep -q '"level":"INFO".*horcht auf' "$tmp/logs/karteikarten.log" || fehler "Logdatei ohne JSON-Startzeile"
echo "ok: läuft als Nutzer $uid, Logdatei mit JSON-Startzeile geschrieben"
anmeldung="$(holen /login/)"
echo "$anmeldung" | grep -qi '^content-security-policy:' || fehler "Content-Security-Policy fehlt"
echo "$anmeldung" | grep -qi '^x-content-type-options: nosniff' || fehler "nosniff fehlt"
echo "$(holen /system)" | head -1 | grep -q ' 302' || fehler "/system ohne Anmeldung nicht 302"
echo "ok: Sicherheits-Header gesetzt, /system verlangt Anmeldung"
# SIGTERM: docker stop endet geordnet, nicht erst mit SIGKILL nach 10 s (KK-44).
beginn="$(date +%s%N)"
docker stop -t 10 "$dienst" >/dev/null
dauer_ms="$(( ($(date +%s%N) - beginn) / 1000000 ))"
code="$(docker inspect -f '{{.State.ExitCode}}' "$dienst")"
[ "$dauer_ms" -lt 5000 ] || fehler "docker stop dauerte ${dauer_ms} ms (SIGTERM übergangen?)"
[ "$code" = 0 ] || fehler "Exit-Code nach docker stop: $code"
echo "ok: docker stop in ${dauer_ms} ms, Exit 0"
echo "Rauchtest bestanden: $image"
