#!/usr/bin/env bash
# Stempel für `make rust-szenarien` (KK-25): Der volle Lauf ist Pflicht vor dem Merge von Code
# unter rust/, features/ und tests/bdd/. Damit das nicht bei der Verabredung bleibt, schreibt ein
# erfolgreicher Lauf einen Stempel; der Push-Hook prüft ihn.
#
#   szenarien-stempel.sh schreiben   nach erfolgreichem vollen Lauf (ruft rust/scripts/szenarien.sh)
#   szenarien-stempel.sh pruefen     im Push-Hook; Rückgabe 0 = in Ordnung, 1 = Lauf fehlt
#
# Der Stempel steht außerhalb des Repos (KK_STEMPEL_DIR, sonst ~/.cache/karteikarten/szenarien)
# und trägt als Namen den Hash der geprüften Dateien. Der Hash ist der Inhalt von `git ls-tree`
# für rust/, features/ und tests/bdd/ ohne Markdown (Doku) und ohne rust/docs/: Eine reine
# Doku-Änderung ändert ihn nicht, also verfällt der Stempel nicht und der Hook blockiert Doku-PRs
# nicht. Vorlage: SwimManager rust/scripts/szenarien-stempel.sh (L2-rust-dod „Gate in drei Stufen“).
set -euo pipefail

WURZEL="$(git rev-parse --show-toplevel)"
cd "$WURZEL"
PFADE=(rust features tests/bdd)
STEMPEL_DIR="${KK_STEMPEL_DIR:-${XDG_CACHE_HOME:-$HOME/.cache}/karteikarten/szenarien}"

# Dateien, die den Stempel entwerten: alles außer Markdown und rust/docs/.
ist_relevant() {
    case "$1" in
        *.md | rust/docs/*) return 1 ;;
        *) return 0 ;;
    esac
}

# Hash der geprüften Dateien im Stand `$1` (ein Commit).
hash_von() {
    local stand="$1" modus art blob pfad
    while IFS=$'\t' read -r kopf pfad; do
        ist_relevant "$pfad" || continue
        read -r modus art blob <<<"$kopf"
        printf '%s %s %s\n' "$modus" "$blob" "$pfad"
    done < <(git ls-tree -r "$stand" -- "${PFADE[@]}") | sha256sum | cut -d' ' -f1
}

geaenderte_dateien() {
    local basis
    basis="$(git merge-base origin/main HEAD 2>/dev/null)" || return 1
    git diff --name-only "$basis" HEAD -- "${PFADE[@]}"
}

befehl="${1:-}"
case "$befehl" in
schreiben)
    # Nur für einen eingecheckten Stand: Der Lauf prüft den Arbeitsbaum, der Stempel gilt aber
    # dem Commit. Mit Änderungen daran wäre beides nicht dasselbe.
    if [ -n "$(git status --porcelain -- "${PFADE[@]}")" ]; then
        echo "Stempel NICHT geschrieben: Änderungen unter ${PFADE[*]} sind nicht eingecheckt." >&2
        echo "Erst committen, dann make rust-szenarien erneut laufen lassen." >&2
        exit 0
    fi
    hash="$(hash_von HEAD)"
    mkdir -p "$STEMPEL_DIR"
    printf '%s\n%s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$(git rev-parse HEAD)" >"$STEMPEL_DIR/$hash"
    echo "== Stempel geschrieben: ${hash:0:12} (Stand $(git rev-parse --short HEAD))"
    # Alte Stempel aufräumen (älter als 60 Tage).
    find "$STEMPEL_DIR" -type f -mtime +60 -delete 2>/dev/null || true
    ;;
pruefen)
    if ! geaendert="$(geaenderte_dateien)"; then
        echo "rust-szenarien: origin/main fehlt, Änderungen nicht bestimmbar; Prüfung gilt als nötig." >&2
        geaendert="(unbekannt)"
    fi
    relevant=0
    while IFS= read -r datei; do
        [ -z "$datei" ] && continue
        if [ "$datei" = "(unbekannt)" ] || ist_relevant "$datei"; then
            relevant=1
            break
        fi
    done <<<"$geaendert"
    if [ "$relevant" -eq 0 ]; then
        echo "rust-szenarien: keine Änderung an Code, Szenarien oder Steps gegenüber origin/main (nur Doku), kein Stempel nötig."
        exit 0
    fi
    # `make rust-release` ändert nur Version und Changelog und pusht selbst; der Stand davor war
    # gemerged, also geprüft.
    basis="$(git merge-base origin/main HEAD 2>/dev/null || true)"
    if [ -n "$basis" ] && ! git log --format=%s "$basis..HEAD" | grep -qv '^chore(release): '; then
        echo "rust-szenarien: nur Release-Commits, kein Stempel nötig."
        exit 0
    fi
    hash="$(hash_von HEAD)"
    if [ -f "$STEMPEL_DIR/$hash" ]; then
        echo "rust-szenarien: Stempel für diesen Stand vorhanden (${hash:0:12})."
        exit 0
    fi
    {
        echo "rust-szenarien nicht gelaufen für diesen Stand (${hash:0:12})."
        echo "Dieser Push ändert Code, Szenarien oder Steps (rust/, features/, tests/bdd/)."
        echo "Erst einchecken, dann: make rust-szenarien  (schreibt den Stempel), dann erneut pushen."
        echo "Bewusst überspringen: SKIP=rust-szenarien-stempel git push (steht dann im Protokoll des Hooks)."
    } >&2
    exit 1
    ;;
*)
    echo "Aufruf: $0 schreiben|pruefen" >&2
    exit 2
    ;;
esac
