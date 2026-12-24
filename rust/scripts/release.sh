#!/usr/bin/env bash
# release.sh — Version aus Conventional Commits (git-cliff), CHANGELOG, Commit, Tag, Push.
#   rust/scripts/release.sh --dry-run   nächste Version (letzte Zeile, ohne v), schreibt nichts
#   rust/scripts/release.sh             setzt das Release (nach dem Umschalten über `make release`)
# Vertrag mit infrastruktur/scripts/ship.sh: letzte Zeile des Trockenlaufs = nächste Version ohne
# "v"; ist nichts fällig, die aktuelle; `release` endet mit Exit 3, wenn nichts fällig ist.
# Vorlage: Skill L2-rust-dod (reference/release.sh), wie SwimManager, angepasst an rust/.
#
# Gesperrt vor dem Umschalten: Solange pyproject.toml semantic-release konfiguriert, releast die
# Django-Fassung; zwei Werkzeuge an einer Tag-Reihe vergäben Versionen doppelt. Der Umschalt-PR
# entfernt [tool.semantic_release] (rust/docs/betrieb.md), dann fällt die Sperre von selbst.
set -euo pipefail
cd "$(dirname "$0")/../.."

modus="${1:-release}"
branch="${RELEASE_BRANCH:-main}"
export PATH="$HOME/.cargo/bin:$PATH"
cliff=(git-cliff --config rust/cliff.toml)

letzter="$(git describe --tags --abbrev=0 --match 'v[0-9]*' 2>/dev/null || true)"
[[ -n "$letzter" ]] || { echo "release: kein Tag vX.Y.Z vorhanden" >&2; exit 1; }
naechster="$("${cliff[@]}" --bumped-version 2>/dev/null)"
if [[ "$modus" == "--dry-run" ]]; then echo "${naechster#v}"; exit 0; fi

if grep -q '^\[tool.semantic_release\]' pyproject.toml 2>/dev/null; then
  echo "release: gesperrt, pyproject.toml konfiguriert noch semantic-release (Django releast)." >&2
  echo "         Weg: rust/docs/betrieb.md, Umschalt-Checkliste." >&2
  exit 2
fi
if [[ "$naechster" == "$letzter" ]]; then
  echo "release: nichts fällig (seit $letzter nur Commits ohne feat/fix)" >&2; exit 3
fi
[[ "$(git rev-parse --abbrev-ref HEAD)" == "$branch" ]] || { echo "release: nicht auf $branch" >&2; exit 1; }
[[ -z "$(git status --porcelain)" ]] || { echo "release: Arbeitskopie nicht sauber" >&2; exit 1; }
if git remote get-url origin >/dev/null 2>&1; then
  git fetch -q origin "$branch" --tags
  [[ "$(git rev-parse HEAD)" == "$(git rev-parse "origin/$branch")" ]] || { echo "release: $branch ist nicht auf dem Stand von origin" >&2; exit 1; }
fi
! git rev-parse -q --verify "refs/tags/$naechster" >/dev/null || { echo "release: Tag $naechster existiert schon" >&2; exit 1; }

zuruecksetzen() { git reset -q --hard HEAD; echo "release: abgebrochen, Arbeitskopie zurückgesetzt" >&2; }
trap zuruecksetzen ERR
cargo set-version --manifest-path rust/Cargo.toml --workspace "${naechster#v}"
"${cliff[@]}" --unreleased --tag "$naechster" --prepend CHANGELOG.md
git add rust/Cargo.toml rust/Cargo.lock CHANGELOG.md
git commit -q -m "chore(release): $naechster"
git tag -a "$naechster" -m "$naechster"
trap - ERR
if git remote get-url origin >/dev/null 2>&1; then
  git push -q origin "$branch" "$naechster" || { echo "release: Tag $naechster liegt lokal, Push schlug fehl; erneut: git push origin $branch $naechster" >&2; exit 1; }
fi
echo "release: $naechster"
