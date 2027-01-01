# Stand der Rust-Fassung

Zweig `feat/rust`, kein Merge nach `main` vor dem Umschalten (`bauplan.md`). Gemessen: `messwerte.md`.

| Welle | Stand | Was grün ist |
|---|---|---|
| W0 Gerüst | grün (24.12.2026) | Workspace, Toolchain 1.100.1, Lints, `deny.toml` mit `allow-git`, `arch.sh`, Make-Ziele `rust-*`, pre-commit/pre-push |
| W1 Domäne (KK-32) | 1a bis 1e grün, 1f offen | Begriffe und Ids, Leitner, Antwortprüfung, Lernmodi, Abfrage, Kartenauswahl, kombiniertes Lernen, Übungssets, Statistik, Startseite, Blockauswahl, Profil; 89 Domänen-Szenarien, Vertragsfälle für alle Port-Methoden gegen den Speicher |
| W2 SQLite (KK-33) | 2a bis 2d grün (24.12.2026) | Schema-Abzug `adapter/db-sqlite/schema/django.sql` (25 Tabellen, 10 Migrationen) mit Wächter; `db-sqlite` setzt alle Ports um (`query!` gegen Cache, E1); eigene Tabelle `rs_sitzung`; 10 Vertragsfälle je Adapter (Speicher und SQLite, 36 Port-Methoden), Django-Formate eigens geprüft |
| W5 Oberfläche (KK-36) | Rahmen, 5a bis 5f grün (24.12.2026) | 5f JSON-Upload (KK-18, KK-40): `/lerninhalte/hochladen/` → Vorschau → Einspielen → Ergebnis, nur Mitarbeiter, Link unter „Mehr“; Datei streng geprüft (`domain/src/lerninhalt.rs`, höchstens 2 MB, nur `.json`, Meldungen ohne Dateiinhalt), Abgleich per Begriff mit Lernstand (`anwendung/einspielen.rs`), fehlende Karten nur mit angekreuzter Bestätigung entfernt, Port `Einspielen` (eine Transaktion), Entwürfe im Arbeitsspeicher (E10); 11 Domänen-Szenarien, Vertragsfall `einspielen` für beide Adapter, 6 Web-Tests (`adapter/web/tests/hochladen.rs`), Sichtprüfung 360 px und Browser-Test von `seite.js` (Dialog, Klappmenü, Sofort-Senden) ohne Funde an den neuen Seiten. 5e Benutzer (Port `Kontenpflege`, Kennwort-Reset beendet die Sitzungen) und Sicherung (Port `Sicherung`, Verzeichnis `KK_SICHERUNG`, Format wie `JSONExporter`); 5b Lernen, Kombiniert, Offline-Seite, Tipp-Antwort; 5c Übungssets; 5d Verwaltung mit Port `Pflege` (Blöcke, Karten, CSV-Import, Bücher, Kapitel), APPEND_SLASH; Standardliste 478 Szenarien grün. Rahmen: `basis.html` 1:1 nach `base.html`, Bootstrap 5.3.2 und Icons 1.11.1 lokal unter `/static/vendor/` (SRI-Prüfsummen von jsdelivr geprüft), Stile in `static/karteikarten.css` (statt `<style>` und `style=`), Inline-Skript als `static/js/seite.js`, Rückfrage vor dem Löschen als Dialog statt `confirm()`; Sitzungswerte in `rs_sitzung.daten` (Port `sitzungsdaten_setzen`), Meldungen wie Djangos `messages`; 5a Startseite, Fortschritt, Blockfortschritt, Mehr, Profil, Blockauswahl: `startseite.feature` gegen Rust grün; UI-Wächter (`rust/scripts/ui-waechter.sh`) ohne Funde |
| W6 Betrieb (KK-37, KK-41) | KK-41, 6a bis 6d grün, 6e vorbereitet (24.12.2026) | **KK-41** Systemseiten aus dem Chassis (`chassis-system-web`, Pin seit KK-42 `rust-v0.4.0` für alle Chassis-Crates) unter `/system`, nur Mitarbeiter, Rahmen `basis.html`, Klassen-Nachbau in `karteikarten.css` (E11), Protokoll als JSON-Zeilen an `KK_LOGDATEI`, 9 Web-Tests. **6a** `Dockerfile` (bis zum Umschalt-PR `rust/Dockerfile`; Kontext Wurzel, cargo-chef, Chassis-Token als BuildKit-Secret, Nutzer 10001, `HEALTHCHECK`), `scripts/docker-bau.sh`, `scripts/image_rauchtest.sh` grün. **6b** `scripts/release.sh` + `cliff.toml`, gesperrt bis zum Umschalt-PR (`betrieb.md`). **6c** Übernahme- und Rückweg-Probe synthetisch ohne Unterschiede (`scripts/uebernahme_probe.py`), dabei behoben: CSRF-Drehung bei der Anmeldung, Ids bei Upserts (Widersprüche 31, 32); Import-Dateien-Probe 10/10. **6d** Messwerte in `messwerte.md`. **6e** Umschalt-Checkliste und Rückweg in `betrieb.md`. Umschalt-PR als Entwurf (`feat/rust-umschalten`: Dockerfile an der Wurzel, Makefile mit `release`/`docker-build`/`image-rauchtest`, semantic-release entfernt, `app-info.yml` `version_source: rust/Cargo.toml`), INFRA-515 umgesetzt. Offen: Probe an der Borg-Kopie, PWA-Probe am Gerät, Merge und Termin |
| W3 Web (KK-34) | 3a bis 3d grün (24.12.2026) | `adapter/web` (axum, Askama): `/health/`, Fehlseiten, Sicherheits-Header mit CSP, Anmelden/Abmelden mit `rs_sitzung`, Login-Sperre (5/30 min, 429), Kennwortwechsel mit Pflicht-Weiche, CSRF wie Django, Hüllen aller 70 Routen; echte Umwelt `adapter/umwelt-system` (Europe/Berlin); HTTP-Szenarien `oeffentlich`, `anmeldung`, `rollen`, `sicherheit` gegen Rust: 235 grün, 6 `@nur_django` (Admin, keine CSP, Version 1.x) |
| W4 Sync, PWA (KK-35) | 4a und 4b grün (24.12.2026) | `api/karte/<id>/antwort/`, `api/sync/pull/`, `api/sync/push/` (Web-Adapter `abgleich`); neuer Port `Offline` (Blöcke und Karten mit allen Feldern der Offline-Nutzung) in Speicher und SQLite samt Vertragsfall; `/sw.js` mit Cache `karteikarten-rs-v1` und `no-cache`, Bootstrap 5.3.2 und Icons 1.11.1 unter `/static/` (aus dem npm-Paket, Prüfsumme wie Registry), Symbole als Dateien im Manifest, `offline-learning.js` ohne Inline-Handler und `style=`; `tests/js/` läuft gegen `pwa/` (Test `pwa_js`); HTTP-Szenarien `sync` (ohne die Seite `/lernen/offline/`, Welle 5) und die Antwort-Szenarien aus `lernen`: 32 grün gegen Rust |

## Offen in Welle 1

- ~~**1f JSON-Import**~~ (erledigt in W5 5f nach KK-40: Abgleich per Begriff, Lernstand bleibt; der Import-Ordner entfällt, KK-18).
- Pflege von Lernstoff und Konten (Verwaltung) hat noch keine Ports; der Speicher legt an, was die
  Szenarien brauchen („Vorbereiten“). Die Ports kommen mit Welle 5.
- Sitzungszustand der Abfrage (`Lernsitzung`: Kartenauswahl, letzte Karte, Leiste): die Spalte
  `rs_sitzung.daten` steht bereit, gefüllt wird sie mit den Lernseiten in Welle 5.

## Offen aus Welle 3

- ~~Meldungen~~ (erledigt in W5: `rahmen::Sitzungsdaten::melden`, gezeigt und verbraucht von Seiten, deren
  Django-Vorlage `messages` zeigt).
- ~~`APPEND_SLASH`~~ (erledigt in W5: 301 wie Django).
- ~~Kennwort-Reset durch Mitarbeiter beendet die Sitzungen~~ (erledigt in W5 5e).

## Offen aus Welle 4

- Die Seite `/lernen/offline/` (Vorlage, Handler, Szenario am Ende von `sync.feature`) baut Welle 5;
  KK-35 zählt sie zu Welle 4. Der Läufer nimmt das Szenario bis dahin aus (`not offlinelernen`).
- Für die Vorlagen von Welle 5: Bootstrap unter `/static/bootstrap/5.3.2/bootstrap.min.css` und
  `…/bootstrap.bundle.min.js`, Icons unter `/static/bootstrap-icons/1.11.1/bootstrap-icons.css`,
  Symbol `/static/symbole/symbol-192.png` (etwa für `apple-touch-icon`). Die Anmeldung des Service
  Workers kommt mit `static/js/seite.js` (`vorlagen-csp.md`). Die Karten-Klassen der Offline-Seite
  (`flashcard`, `card-front`, `card-back`) stellt deren Stylesheet.
- Der Wechsel des Service Workers an einem echten Gerät ist erst in Welle 6 geprobt (PWA-Probe).

## Aufbau

- `domain/`: `id`, `lernstoff`, `leitner`, `antwortpruefung`, `lernmodus`, `abfrage`, `statistik`,
  `ports` (Lernstoff, Lernstand, Konten, Uebungssets, zusammen `Bestaende`; `Umwelt` für Uhr und
  Zufall), `anwendung/` mit `fassade.rs` als einzigem Weg des Web-Adapters.
- `adapter/db-memory`, `adapter/umwelt-test`: Attrappen, nur hinter Feature `demo`.
- `adapter/db-sqlite`: SQLite auf dem Django-Schema; `schema/` (Abzug, Prüfsummen der Migrationen,
  `rs.sql`), `.sqlx` (Abfrage-Cache). Neu erzeugen: `rust/scripts/schema-abzug.sh`,
  `rust/scripts/sqlx-cache.sh` (Entscheidungen E1 bis E4 in `entscheidungen.md`).
- `adapter/web`: Router, Schichten (auflösen, Sitzung, Pflicht, CSRF), Anmeldung, Hüllen, PWA-Dateien
  (`pwa/`, für Rust angepasst in Welle 4), statische Dateien `static/` unter `/static/`, eingebaut ins Programm; `adapter/umwelt-system`: Uhr, Zeitzone, Zufall.
- `app`: liest `KK_DATENBANK_URL`, `KK_ADRESSE`, `KK_GEHEIMNIS`, `KK_HINTER_PROXY`,
  `KK_KENNWORT_RUNDEN`; `karteikarten --health` für Docker.
- HTTP-Szenarien gegen Rust: `rust/scripts/http-szenarien.sh` (Teil von `make rust-szenarien`), Saat
  `tests/szenarien/http/saat_rust.py` (`KK_SAAT`), Szenarien mit `@nur_django` laufen dort nicht.
- `tests/szenarien/domaene.rs` (cucumber, `features/domaene/`), `vertraege.rs` (`faelle!` je Adapter).
