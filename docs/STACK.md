# Stack, Struktur und Betrieb im Detail

Ergänzt `AGENTS.md`. Deployment-Fakten (Host, Image, Container, Pfade) stehen nur in
`app-info.yml` → `deployment`. Betrieb, Umgebung, Umschalten und Rückweg: `rust/docs/betrieb.md`.

## Struktur

```
rust/                      # der Dienst (seit 2.0.0), Cargo-Workspace
  domain/                    # Regeln, Ports, Anwendungsfälle (fassade.rs) — hier anfangen
  adapter/db-sqlite/         # SQLite auf dem Django-Schema (schema/django.sql), rs_-Tabellen
  adapter/db-memory/         # Speicher-Adapter, nur Feature demo (Tests, make run)
  adapter/web/               # axum, Askama, Bootstrap lokal, PWA, CSP, /system
  adapter/umwelt-*/          # Uhr, Zeitzone, Zufall (echt bzw. fest für Tests)
  app/                       # Konfiguration aus der Umgebung, Verdrahtung, `karteikarten --health`
  tests/szenarien/           # Domänen-Szenarien (features/domaene) und Vertragstests der Ports
  scripts/                   # docker-bau, image_rauchtest, release, szenarien, arch, Stempel
  docs/                      # Bauplan, Stand, Entscheidungen, Widersprüche, Betrieb, Messwerte
features/                  # domaene/ (gegen Rust in cargo) und http/ (HTTP-Szenarien)
tests/bdd/http/            # pytest-bdd-Schritte der HTTP-Szenarien, laufen gegen Rust
tests/js/                  # node --test für die PWA-Skripte (Rust-Test pwa_js)
docs/                      # Fachliche Beschreibung, KI-Import, JSON-Schema unter input/json/schema/
Dockerfile, .dockerignore  # Image der Rust-Fassung, Kontext Wurzel
scripts/image_rauchtest.sh # Einstieg für deploy-lokal.sh
src/, manage.py, tests/test_*.py, scripts/seed_*.py
                           # Archiv: Django-Fassung bis Ende des Rückwegs, nicht gebaut, nicht im Gate
```

Kern-Entitäten (Schema der Django-Fassung, unverändert): Schulfach, Jahrgangsstufe,
Lehrwerk/LehrwerkUnit, Lernblock, Karteikarte, Test, ImportLog, Lernergebnis,
Tages-/Globale-/BenutzerStatistik, BenutzerLernblock, BenutzerKarteStatus.

## Make-Targets

| Befehl | Zweck |
|---|---|
| `make setup` | venv (`python3.15`, Szenarien, ruff, pre-commit) und gepinnte Rust-Werkzeuge |
| `make run` | Entwicklungsserver mit Speicher-Adapter (Feature `demo`) |
| `make test` | Rust-Tests ohne Datenbank |
| `make dod` (= `make check`) | Gate: ruff, `rust-dod` (fmt, clippy, Tests, arch, deny, machete) |
| `make szenarien` | voller Lauf: ignorierte Tests, HTTP-Szenarien gegen Rust, UI-Wächter; schreibt den Stempel |
| `make docker-build` | Image bauen (`rust/scripts/docker-bau.sh`), letzte Zeile = Etikett |
| `make image-rauchtest IMAGE=…` | Rauchtest gegen das gebaute Image |
| `make release-dry-run` | nächste Version (git-cliff), ändert nichts |
| `make release` | lokal: Version in `rust/Cargo.toml`, CHANGELOG, Commit, Tag, Push — kein Image, kein Deploy |
| `make deploy` | Hinweis auf den Weg live: `infrastruktur/scripts/ship.sh ~/git/karteikarten` |
| `make django-dod` | Archiv: altes Python-Gate, nur für einen Fix am Rückweg |

Das Gate läuft als pre-push-Hook (`.pre-commit-config.yaml`); beim Commit `rust-schnell`,
Autofixes und gitleaks, beim Push `make dod` und der Stempel von `make szenarien`. Release und
Deploy laufen lokal (Actions ist aus): `ship.sh` ruft `make release-dry-run` und `make release`
in einem frischen Klon von `origin/main` und rollt dann über `deploy-lokal.sh` nach Unraid aus
(Image lokal gebaut, Rauchtest, per ssh geladen). `release-local` / `release-dry-run-local` sind
nur noch Aliase.

## Tests

- Domäne: cucumber über `features/domaene/` und Unit-Tests, Vertragsfälle je Port gegen Speicher
  und SQLite (`rust/tests/szenarien/`).
- HTTP: `features/http/` mit den Schritten unter `tests/bdd/http/`, gegen das Rust-Programm
  (`rust/scripts/http-szenarien.sh`, Saat `rust/tests/szenarien/http/saat_rust.py`); Szenarien
  mit `@nur_django` laufen nicht.
- PWA-JavaScript: `node --test` unter `tests/js/` (Rust-Test `pwa_js`), braucht Node.js (>= 20).

## Version und Health

- Version: eine Quelle, `[workspace.package] version` in `rust/Cargo.toml`, gesetzt von
  `make release`, nie von Hand; sichtbar in `/health/`, im Fuß und unter `/system`.
- `GET /health/`: JSON-Contract ohne Auth, prüft Datenbank + Speicher; Docker-`HEALTHCHECK`
  über `karteikarten --health`.

## Lerninhalte einspielen

- **JSON:** Verwaltung → „Lerninhalte hochladen“ (`/lerninhalte/hochladen/`, nur Mitarbeiter):
  Vorschau, Bestätigung, Ergebnis; Abgleich per Begriff, der Lernstand bleibt (KK-40). Schema
  `docs/input/json/schema/lerninhalt_schema.json`, Beispiele daneben, Struktur
  `meta → inhalt → units → bloecke → karten`. Inhalte per KI erzeugen: `docs/KI_IMPORT_ANLEITUNG.md`.
- **CSV:** in der Verwaltung beim Lernblock (Spalten `vorne;hinten;beispiel;tags`).
- Kein Import-Ordner und kein Auto-Import mehr (KK-18).
