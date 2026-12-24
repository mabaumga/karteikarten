# Entscheidungen beim Bau der Rust-Fassung

Was der Bauplan offen ließ und beim Bauen entschieden wurde, mit Messung und Grund. Größere
Entscheidungen bleiben ADRs (`docs/adr/`); hier stehen die der Umsetzung.

## E1: `sqlx::query!` mit Cache gegen den Schema-Abzug (W2, KK-33, 24.12.2026)

**Entscheidung:** Alle Abfragen des SQLite-Adapters laufen über `sqlx::query!` / `query_as!` /
`query_scalar!`. Der Cache liegt in `rust/adapter/db-sqlite/.sqlx` und entsteht mit
`rust/scripts/sqlx-cache.sh` aus `schema/django.sql` (Abzug) und `schema/rs.sql`. Gebaut wird ohne
Datenbank: Ist `DATABASE_URL` nicht gesetzt, lesen die Makros den Cache.

**Gemessen** (Probe mit drei typischen Abfragen, eigenes Build-Verzeichnis, sonst nichts lief):

| Größe | Laufzeit-SQL (`query` + `bind`) | `query!` |
|---|---|---|
| Bau frisch | 14,6 s | 18,9 s (+4,3 s für `sqlx-macros`) |
| Bau nach Änderung einer Datei | 0,6 bis 1,3 s | 0,3 s (aus dem Cache) |
| Cache zweimal erzeugt (Datei mit Daten, frische Datei) | – | gleiche Prüfsumme, also stabil |
| Fehler beim Bau gefunden | keiner | Spalten `date`/`datetime` des Django-Schemas ohne Typzuordnung (mit Feature `chrono` gelöst); Nullbarkeit aus `LEFT JOIN` richtig erkannt |

**Warum:** Django besitzt das Schema bis zum Umschalten. Ändert es sich (neue Migration, Wächter
`tests/schema_waechter.rs`), prüft der neu erzeugte Cache jede Abfrage gegen das neue Schema beim
Bauen; Laufzeit-SQL fiele erst in den Vertragstests auf, und nur für die Fälle, die es gibt. Der Preis
(4 s beim frischen Bau, ein Skript) ist klein; der Cache war stabil, damit gilt die Empfehlung des
Bauplans.

**Folgen und Regeln:**

- Mengen gehen als JSON-Liste an `json_each(?)` (SQLite kann keine Felder binden).
- Zeitpunkte werden als Text im Django-Format gebunden (`django_zeit`: ohne Bruchteil bei 0 µs,
  sonst sechs Stellen), gelesen über die Zuordnung von `chrono`.
- Ändert sich eine Abfrage oder das Schema: `rust/scripts/sqlx-cache.sh`, dann den Cache mit
  committen. `sqlx-cli` wird dafür nicht gebraucht (die Makros schreiben selbst mit
  `SQLX_OFFLINE_DIR`); die auf dem Desktop installierte `sqlx-cli` 0.9.1 kennt SQLite nicht.
- Das Make-Ziel `rust-sqlx-cache` meldet noch „nichts zu tun“; es auf das Skript zeigen zu lassen
  ändert das `Makefile` außerhalb von `rust/` und wartet auf Rücksprache.

## E2: Eigene Tabellen idempotent beim Start, ohne `sqlx migrate` (W2)

`sqlx migrate` legt `_sqlx_migrations` an, also eine Tabelle ohne Präfix `rs_`. Deshalb führt
`Sqlite::oeffnen` bei jedem Start `schema/rs.sql` aus (`CREATE TABLE IF NOT EXISTS`). Ändert sich eine
eigene Tabelle später, bekommt sie dort eine eigene, wiederholbare Anweisung.

`rs_sitzung.benutzer_id` verweist mit `ON DELETE CASCADE` auf `auth_user`: Django schaltet in SQLite
die Fremdschlüssel ein; ohne Kaskade könnte die Django-Fassung auf dem Rückweg kein Konto löschen,
das noch eine Rust-Sitzung hat.

## E3: Transaktionen mit `BEGIN IMMEDIATE` (W2)

Jede schreibende Port-Methode ist eine Transaktion. SQLite hebt eine mit `BEGIN` begonnene
Lesetransaktion erst beim ersten Schreiben zur Schreibsperre an; treffen zwei solche aufeinander,
scheitert eine sofort mit „database is locked“, ohne die Wartezeit (`busy_timeout`) zu nutzen.
`BEGIN IMMEDIATE` nimmt die Sperre gleich und wartet sonst.

## E4: Django kaskadiert, das Schema nicht (W2)

Das Django-Schema hat keine Kaskaden in der Datenbank (`DEFERRABLE INITIALLY DEFERRED`, ohne
`ON DELETE`). Wo Django beim Löschen abhängige Zeilen mitnimmt, löscht der Adapter sie ausdrücklich
in derselben Transaktion (bisher: Test samt `karteikarten_test_karten`). Für die Verwaltung (W5) gilt
dasselbe bei Block, Karte, Buch, Kapitel und Konto.

## E5: Sitzungs-Cookie heißt `sessionid` (W3, KK-34)

ADR 0002 nennt „Cookie mit eigenem Namen“. Die HTTP-Szenarien setzen für angemeldete Konten das
Cookie `sessionid` (`tests/bdd/http/conftest.py`, unverändert für beide Fassungen). karteikarten ist
eigenständig (kein gemeinsamer Portal-Ursprung), und ein altes Django-Cookie gilt in Rust einfach
nicht (unbekannter Hash). Deshalb bleibt der Name `sessionid`; das CSRF-Cookie heißt wie bei Django
`csrftoken`, weil das JavaScript der PWA es liest.

## E6: CSRF-Geheimnis aus Cookie und Server-Geheimnis abgeleitet (W3)

Wie FinanceHub: Jeder nicht leere Wert im Cookie `csrftoken` gilt, das Geheimnis für `chassis-csrf`
wird per HMAC-SHA256 aus ihm und `KK_GEHEIMNIS` abgeleitet. So bleiben Browser mit einem
Django-Cookie (ein Jahr gültig) nach dem Umschalten nicht dauerhaft bei 403 hängen, und ein
eingeschleustes Cookie nützt ohne Server-Geheimnis nichts. Fehlt `KK_GEHEIMNIS`, entsteht beim Start
ein zufälliges (offene Formulare gelten nach einem Neustart nicht mehr).

## E7: Login-Sperre im Arbeitsspeicher (W3)

Die Sperre (5 Fehlversuche je Adresse und Benutzername, 30 Minuten, `chassis-zugang`) liegt wie bei
FinanceHub im Arbeitsspeicher; ein Neustart hebt sie auf. Eine Tabelle `rs_anmeldesperre` wäre nur
nötig, wenn mehrere Prozesse liefen; karteikarten läuft in einem.

## E8: Seitenhüllen über eine Routentabelle (W3, 3d)

Die 62 Routen ohne eigenen Handler stehen in `adapter/web/src/huellen.rs` als Tabelle (Muster, Name
aus `urls.py`, Zugang, Art). Ein gemeinsamer Handler prüft in Djangos Reihenfolge Anmeldung,
Mitarbeiterrolle, Methode und Objekte; Platzhalter heißen nach der Art des Objekts (`{block}`,
`{test}`, …). Davor lösen Schichten nur für bekannte Routen auf (`route_layer`): Nummern-Platzhalter
mit Text sind 404, dann Sitzung, Pflicht-Weiche, CSRF. Welle 4 und 5 ersetzen Einträge durch eigene
Handler; eine Seite zeigt bis dahin 200, eine Aktion antwortet nach den Prüfungen 501.

## E9: Zeitzone mit `jiff` statt `chrono-tz` (W3)

`chrono-tz` ist als nicht gepflegt gemeldet (RUSTSEC-2026-0555, `cargo deny` hält an). Die echte
Umwelt (`adapter/umwelt-system`) rechnet Tag und Tagesgrenzen in Europe/Berlin deshalb mit `jiff`
(eingebaute Zeitzonendaten, wie FinanceHub); die Domain bleibt bei `chrono`. Sommerzeit,
Winterzeit und die Umstellungstage (23 und 25 Stunden) sind Unit-Tests.

## E10: JSON-Upload mit Vorschau, Abgleich per Begriff, Entwurf im Arbeitsspeicher (W5 5f, KK-18, KK-40)

**Entscheidung (Marc, 24.12.2026):** Lerninhalte kommen per Upload (kein Import-Ordner, kein
Scheduler); ein erneuter Upload gleicht Karten **per Begriff im Block** ab und lässt Lernstand und
Antworten stehen. Karten, die in der Datei fehlen, bleiben, außer die Vorschau wird mit angekreuztem
Feld „entfernen“ bestätigt. Django löscht dagegen alle Karten eines vorhandenen Blocks und legt sie
neu an (`create_or_update_lernblock`, Lernstand weg; `test_json_import.py` hält das fest).

**Umsetzung:**

- Schlüssel wie Djangos `get_or_create`: Buch per Name und Band, Schulfach per Name, Jahrgangsstufe per
  Stufe, Kapitel per Name im Buch, Block per Name im Kapitel, Karte per Begriff (eindeutiger Index
  `lernblock_id, begriff`). Gleicher Inhalt heißt alle gespeicherten Felder gleich (JSON-Felder als Wert
  verglichen, Reihenfolge der Schlüssel zählt, weil das erste Zusatzfeld `zusatz_label` wird).
- Die Domain rechnet den ganzen **Plan** (anlegen, ändern, unverändert, fehlt) und reicht ihn in einem
  Aufruf an den Port `Einspielen` (eine Transaktion; jeder Verweis wird über die betroffenen Zeilen
  geprüft, sonst Fehler und Rückrollen). Vor dem Schreiben rechnet sie den Plan neu: Weicht er von der
  gezeigten Vorschau ab, wird nichts geschrieben und die neue Vorschau gezeigt.
- Die geprüfte Datei und ihre Vorschau liegen bis zur Bestätigung als **Entwurf je Konto im
  Arbeitsspeicher** des Web-Adapters (30 Minuten, ein Entwurf je Konto, Token im Formular). Gemessen
  war das die einfachste Lösung ohne neue Tabelle und ohne große Sitzungswerte; ein Neustart verwirft
  den Entwurf (dann neu hochladen). Wie bei der Login-Sperre (E7) reicht das, weil karteikarten in einem
  Prozess läuft. Die Datei wird nie auf die Platte geschrieben.
- JSON-Felder schreibt der Dienst wie Djangos `JSONField` (`json.dumps`, `ensure_ascii`), damit die
  Django-Fassung auf dem Rückweg dieselben Werte liest.
- Prüfung **streng** (Marc: „JSON streng validieren“): Djangos Pflichtfeld-Meldungen in Djangos
  Reihenfolge, dazu Typen nach dem Schema, Längen der Spalten, doppelte Unit- und Blocknamen; die
  Meldung nennt nur die Stelle, nie den Inhalt (`widersprueche.md` Nr. 23 bis 27).

## E11: Systemseiten aus dem Chassis, `/health/` bleibt eigen (W6, KK-41, 24.12.2026)

**Entscheidung:** Die Systemseiten kommen aus `chassis-system-web` (Tag `rust-v0.2.0`, A-95) unter
`/system`; einen Eigenbau gibt es nicht. Die Django-Fassung hatte keine (`app-info.yml`:
`system_menu: missing`), die Seiten sind eine bewusste Ergänzung (`widersprueche.md` Nr. 29).

- **Zugang:** angemeldet und Mitarbeiter (`Wirt::zugang` liest das Konto der Sitzung). Anonym:
  Umleitung `/login/?next=…`; Lernende: 403 (Regel des Chassis; Djangos `staff_required` leitet auf `/`,
  aber für diese Seiten gab es kein Django-Verhalten).
- **Rahmen:** `templates/system.html` erbt `basis.html` (Reiter „Mehr“, Navigation, CSRF-Cookie); mit
  `HX-Request` nur das Fragment. Die Fragmente tragen Tailwind-Klassen; karteikarten hat Bootstrap und
  kein Tailwind (ADR 0005). Statt eines Tailwind-Baus gibt `static/karteikarten.css` die rund 50
  benutzten Klassen unter `.systemseiten` nach (Liste aus den Vorlagen des Tags; beim Heben des Pins neu
  abgleichen). Eingang im Menü: „Mehr“ → Verwaltung → System.
- **`/health/` bleibt der eigene Handler** (Django-Vertrag: Pflicht-Weiche, CSRF bei POST, `/health` mit
  301). `chassis_system_web::health` hätte beides nicht und wird nicht eingehängt. Dieselbe
  Datenbankprüfung speist Übersicht, Status und `status.json`.
- **Logs:** Django schrieb nur auf die Konsole. Die Rust-Fassung schreibt jede Zeile auf stderr und als
  JSON-Zeile an `KK_LOGDATEI` (Vorgabe `logs/karteikarten.log` neben der Datenbankdatei, im Image also
  unter dem Datenvolumen); die Seite „Logs“ liest sie mit `DateiTail`. Keine Rotation: Das Volumen
  wächst nur mit Start- und Fehlerzeilen (Kandidat für später, falls es mehr werden).
- **`status.json`** nur mit `HEALTH_DEEP_TOKEN` (Bearer); ohne gesetztes Token immer 403.
- Commit und Bauzeit zeigt die Übersicht aus `KK_GIT_SHA` und `KK_BUILD_TIMESTAMP` (setzt das Image aus
  den Build-Argumenten `GIT_SHA`, `BUILD_TIMESTAMP` von `deploy-lokal.sh`).
- `/system/` (mit Schrägstrich) leitet mit 302 auf `/system`: Unter `nest` liegt die Übersicht ohne
  Schrägstrich; alle Unterseiten gelten mit und ohne.
