# AGENTS.md — karteikarten

Einzige Quelle der Projektregeln für jeden KI-Agenten. Knapp halten: Was nicht bei fast jeder
Aufgabe gebraucht wird, steht in einer verlinkten Datei (Tabelle unten), nicht hier.
Maschinenlesbare Fakten (Deployment, Backup, Monitoring, Plane-Projekt): `app-info.yml`.

## Zweck und Status

Mobile Web-App zum Lernen mit digitalen Karteikarten nach dem Leitner-System (5 Stufen,
Intervalle 1/2/4/7/14 Tage), bidirektional, in Lernblöcken, als PWA offline nutzbar. Login mit
eigenen Sitzungen (`rs_sitzung`) gegen die Konten der Django-Tabellen; Verwaltung nur für
`is_staff`. Bastelprojekt: einfach halten. Seit 2.0.0 ein Rust-Dienst (Migration KK-25).

## Stack und Einstieg

- Rust (axum, Askama, sqlx/SQLite), Bootstrap 5.3.2 lokal, PWA; hexagonal als Cargo-Workspace
  unter `rust/` (Einstieg `rust/domain/src/anwendung/fassade.rs`), Image aus `Dockerfile` an der
  Wurzel. Chassis-Crates privat per Git-Tag (Token als BuildKit-Secret).
- SQLite auf dem **Schema der Django-Fassung** (`rust/adapter/db-sqlite/schema/django.sql`);
  Rust legt nur eigene `rs_`-Tabellen an.
- `src/`, `manage.py`, `tests/test_*.py`: **Archiv** der Django-Fassung für den Rückweg, nicht
  gebaut, nicht im Gate; nicht weiterentwickeln (Fix am Rückweg: `make django-dod`).
- Gate: `make dod` (= `make check`), voller Lauf `make szenarien` (HTTP-Szenarien gegen Rust,
  Stempel für den Push-Hook). GitHub Actions ist **aus** — nur das lokale Gate zählt.

## Harte Regeln

- In der Oberfläche heißt das Leitner-Fach „Stufe“; „Fach“ ist dort das Schulfach. Angezeigt
  wird immer `BenutzerKarteStatus.fach` (persönlich), nie `Karteikarte.fach` (altes globales
  Feld).
- Verwaltendes (Blöcke, Karten, Import, Benutzer, Backup, System) nur mit `is_staff` und in
  eigenen Abschnitten, nie zwischen den Lernaktionen.
- Das Django-Schema nicht ändern (kein `ALTER` auf Django-Tabellen); Eigenes nur in `rs_`-Tabellen
  (`rust/docs/entscheidungen.md`). Der Rückweg auf die Django-Fassung setzt das voraus.
- Version nie von Hand: `make release` setzt sie in `rust/Cargo.toml` (git-cliff).
- SQLite bleibt, kein PostgreSQL; mobile first.
- Tickets nur in Plane, Projekt „Karteikarten“ (`KK`), Beschreibungen als HTML. Nie GitHub
  Issues.

## Aktive Skills

- software/L0-entwicklungsphilosophie
- software/L1-architektur
- software/L1-anforderungen
- software/L1-dokumentation
- software/L2-rust-hex
- software/L2-rust-web
- software/L2-rust-dod

Abweichungen:
- software/L1-api-design: nicht aktiv — `api/…` bedient nur das eigene Frontend (Antworten,
  PWA-Sync), keine fremden Consumer.
- software/L2-django-standard: nicht mehr aktiv seit 2.0.0; galt für die Archiv-Fassung unter `src/`.
- software/L2-rust-web: Bootstrap statt Tailwind (ADR 0005), kein Klassen-Wächter.
- software/L3-deploy-one, L3-deploy-hetzner: nicht aktiv — läuft auf Unraid (`app-info.yml`
  → `deployment`).
- software/opt-in/barrierearm: nicht aktiv — Bastelprojekt, L0-Basis genügt.

## Lies bei Bedarf

| Wenn du … | lies |
|---|---|
| Struktur, Make-Targets, Tests, Version, Health oder Daten-Import im Detail brauchst | `docs/STACK.md` |
| Umgebung, Image, Release-Weg, Umschalten oder Rückweg brauchst | `rust/docs/betrieb.md` |
| Fachlichkeit, Lernmodi, Oberfläche oder Datenmodell verstehen willst | `docs/FACHLICHE_BESCHREIBUNG.md` |
| Lerninhalte per KI für den JSON-Import erzeugen willst | `docs/KI_IMPORT_ANLEITUNG.md`, Schema `docs/input/json/schema/` |
| HTTP-Verhalten, Routen mit Rolle, Widersprüche Doku↔Code, `make szenarien` brauchst | `docs/http-szenarien.md` |
| deployen oder releasen willst | `app-info.yml` → `deployment`; Weg: `infrastruktur/scripts/ship.sh ~/git/karteikarten` |
| am Rust-Code arbeitest (Entscheidungen, Widersprüche zu Django, Stand, Messwerte) | `rust/docs/stand.md`, `entscheidungen.md`, `widersprueche.md`, `docs/adr/` (Sammelticket KK-25) |
