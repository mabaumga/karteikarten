# ADR 0006: Docker-Kontext und eingebettete Dateien der Rust-Fassung

- **Status:** Akzeptiert (entschieden 24.12.2026, Marc: ja; vorgeschlagen 23.12.2026)
- **Ticket:** KK-30 (Sammelticket KK-25), Audit-Frage 14

## Kontext (gemessen 23.12.2026 an `origin/main` `1cc1381`)

- `docs/input` hat **128 MB** in 79 Dateien (45 `jpg`, 4 `jpeg`, 13 `pdf`, 16 `json`, 1 `md`); das
  Repo ohne `.git` und `.venv` 129 MB.
- `.dockerignore` schließt Bilder und PDFs unter `docs/input` **schon aus**, ebenso `*.md`, `data/`,
  Tests und die venvs. Im Django-Image liegen deshalb nur **1,5 MB** unter `/app/docs` (die JSON-
  Dateien); `/app` hat 7,8 MB, davon 5,2 MB `staticfiles`. Der Code liest `docs/input` zur Laufzeit
  nicht (`grep` über `src/`).
- Der Audit-Befund „128 MB im Kontext“ ist damit für die Django-Fassung kleiner als angenommen; der
  Kontext enthält die großen Dateien nicht.

## Entscheidung

1. Die Rust-Fassung baut mit **eigenem Dockerfile und Kontext `rust/`** (wie FinanceHub, E-P9).
   Nichts aus `docs/`, `src/` oder `tests/` liegt im Kontext.
2. **Eingebettet** ins Binary: askama-Vorlagen, `app.css`, Bootstrap (CSS, JS, Icon-Schrift), die
   JavaScript-Dateien der PWA, `manifest.json`, die Version aus `Cargo.toml`. Kein Changelog im Image
   (die Django-Fassung zeigt keinen an).
3. Laufzeit-Daten bleiben außerhalb: `data/` (SQLite), `data/import`, `data/archive` als Volume wie
   heute.
4. In der Django-Fassung wird nichts geändert. Optional (kein Blocker): `docs/` ganz in die
   `.dockerignore`, spart 1,5 MB.

## Alternativen

- Kontext Repo-Wurzel mit erweitertem `.dockerignore`: möglich, aber jede neue Datei im Repo müsste
  geprüft werden; der Kontext `rust/` macht das unnötig.
- `docs/input` aus dem Git-Repo entfernen (z. B. Git LFS): betrifft die Migration nicht; eigenes
  Ticket, falls gewünscht.

## Rückweg

Das Django-Dockerfile bleibt unverändert; das Rust-Dockerfile ist zusätzlich.
