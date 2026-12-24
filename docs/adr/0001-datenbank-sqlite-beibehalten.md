# ADR 0001: Die Rust-Fassung arbeitet auf der bestehenden SQLite-Datei

- **Status:** Akzeptiert (entschieden 24.12.2026, Marc: ja; vorgeschlagen 23.12.2026)
- **Ticket:** KK-26 (Sammelticket KK-25), Audit-Fragen 11 und 12
- **Gilt für:** den Neubau nach Rust (Skill `rust-migration`); die Django-Fassung ändert sich nicht

## Kontext

Die Django-Fassung speichert alles in **einer SQLite-Datei** (`data/db.sqlite3`, 14 Modelle,
11 Migrationen; Tabellen `auth_user`, `django_session`, `karteikarten_*`). Sie läuft als eine Instanz
auf Unraid, gesichert per Borg (`backup.paths: [data]`). `AGENTS.md` legt fest: „SQLite bleibt, kein
PostgreSQL“.

Die beiden Rust-Vorbilder (SwimManager, FinanceHub) arbeiten mit Postgres und sqlx; der Skill nennt
Postgres als Stack. Für karteikarten ist deshalb zu entscheiden, ob die Rust-Fassung auf SQLite bleibt
oder ob vor dem Neubau gewechselt wird.

## Alternativen

| | A: SQLite beibehalten (Empfehlung) | B: vorab auf Postgres wechseln |
|---|---|---|
| Adapter | `sqlx` mit Feature `sqlite`, Laufzeit-SQL mit Bindeparametern (wie FinanceHub E-P4) | `sqlx` Postgres, Muster der Flotte 1:1 |
| Schema-Eigentum | Django bis zum Umschalten; Rust legt nur `rs_`-Tabellen an | ebenso, aber erst nach einem Datenumzug der Django-Fassung |
| Vorarbeit in Django | keine | Postgres-Container auf Unraid, Umzug der Daten (`dumpdata`/`loaddata` oder pgloader), neuer Backup-Weg (`pg_dump`), `AGENTS.md`-Regel aufheben, eigener Release der Django-Fassung |
| Probe an einer Kopie | Datei kopieren (`sqlite3 … ".backup …"`), Wegwerf-Ordner, Sekunden | `pg_dump`/`pg_restore` in Wegwerf-Postgres (Werkzeuge aus FinanceHub übertragbar) |
| Rückweg | Django-Container mit derselben Datei wieder starten; `rs_`-Tabellen stören Django nicht | Django gegen Postgres zurück; ein Rückweg auf SQLite wäre ein zweiter Umzug |
| Backup | unverändert (Borg sichert `data/`) | neu: Dump-Hook in borgmatic, Restore-Probe |
| Betrieb | ein Container, keine zweite Dienstinstanz | zusätzlicher Postgres-Container (Speicher, Updates, Monitor) |
| Belegt in der Flotte | **nicht** (erste Rust-Fassung auf SQLite) | belegt (SwimManager, FinanceHub) |

## Entscheidung

**A: SQLite beibehalten.**

1. Die Rust-Fassung öffnet `data/db.sqlite3` mit `sqlx` (SQLite). Sie liest und schreibt die
   bestehenden Django-Tabellen unverändert; eigene Tabellen tragen das Präfix `rs_` (zuerst
   `rs_sitzung`, ADR 0002) und entstehen per sqlx-Migration.
2. **Django bleibt Eigentümer des Schemas bis zum Umschalten.** Die sqlx-Baseline der Django-Tabellen
   entsteht erst beim Umschalten (Abzug von `sqlite3 data/db.sqlite3 .schema` nach `manage.py migrate`).
   Bis dahin liegt ein Schema-Abzug als Testgrundlage im Repo und wird bei jeder Django-Migration
   nachgezogen.
3. **Formate wie Django:** Zeitpunkte als Text in UTC (`JJJJ-MM-TT HH:MM:SS[.ffffff]`, `USE_TZ=True`),
   Wahrheitswerte als 0/1, Ganzzahl-Schlüssel (`BigAutoField`). Die Vertragstests prüfen beides gegen
   eine von Django migrierte Datei.
4. **Ein Schreiber:** Es läuft immer genau eine Fassung gegen die Datei (Compose-Dienst `karteikarten`
   wechselt nur das Image). SQLite-Sperren schützen vor gleichzeitigem Schreiben nicht fachlich; der
   Ausschluss liegt im Betrieb (Probe-Plan `rust/docs/uebernahme-probe.md`).
5. Jeder schreibende Anwendungsfall ist **ein** Port-Aufruf in **einer** Transaktion (L2-rust-hex).

## Folgen

- Backup und Restore bleiben, wie sie sind (`docs/` der Infrastruktur, Borg-Repo `karteikarten`).
- Nicht belegt in der Flotte: SQLite unter sqlx mit Django-Formaten. Funde (Datumsformat,
  Groß-/Kleinschreibung bei `LIKE`, Sortierung von Umlauten) gehören in `rust/docs/` und an das
  Ticket der Welle 2 (KK-33).
- `libsqlite3-sys` bringt C-Code mit (gebündelt). `unsafe` bleibt im eigenen Code verboten;
  `cargo deny` muss die Lizenz zulassen (Public Domain/MIT).
- Ein späterer Wechsel auf Postgres bleibt möglich, dann aber als eigenes Vorhaben **nach** dem
  Umschalten, mit eigenem Umzug.

## Rückweg

Solange nicht umgeschaltet ist, gibt es nichts zurückzunehmen. Nach dem Umschalten: Rust-Container
stoppen, Django-Image starten; Django ignoriert `rs_`-Tabellen, `django_session` ist unverändert (alle
melden sich einmal neu an). Fällt die Entscheidung später doch auf B, wird Welle 2 (KK-33) neu
geschnitten; Welle 1 (Domäne mit Speicher-Adapter) ist davon nicht betroffen.
