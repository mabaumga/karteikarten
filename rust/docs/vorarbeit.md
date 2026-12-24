# karteikarten nach Rust: Vorarbeit (Überblick)

Stand 24.12.2026 (Entscheidungen von Marc eingetragen). Erster Rust-Pilot der Flotte (danach heilkosten, zuletzt kurse-ui). **Nur
Vorarbeit:** kein Rust-Code, keine Verhaltensänderung der Django-Fassung. Sammelticket **KK-25**
(unter KK-14, flottenweit SW-131). Grundlage: Audit `~/fh-bereinigung/rust-audit-karteikarten.md`,
Skill `rust-migration`, FinanceHub `rust/docs/`.

## Was vorliegt

| Thema | Datei | Ticket |
|---|---|---|
| Datenbank: SQLite beibehalten | `docs/adr/0001-datenbank-sqlite-beibehalten.md` | KK-26 |
| Anmeldung, Kennwörter, Sitzungen, Rollen, Django-Admin | `docs/adr/0002-anmeldung-und-sitzungen.md` | KK-27 |
| PWA, Service Worker, Sync-API | `docs/adr/0003-pwa-service-worker-und-sync.md` | KK-28, KK-38 |
| Chassis-Crates einbinden | `docs/adr/0004-chassis-crates-einbinden.md` | KK-29 |
| Oberfläche, CSP, mobile first | `docs/adr/0005-oberflaeche-csp-ohne-inline.md` | KK-36 (nimmt KK-16 auf) |
| Docker-Kontext | `docs/adr/0006-docker-kontext.md` | KK-30 |
| Messwerte als Vergleichsbasis | `docs/adr/0007-messwerte-als-vergleichsbasis.md`, `rust/docs/messwerte.md` | KK-31 |
| Probe-Plan Übernahme und Rückweg | `rust/docs/uebernahme-probe.md` | KK-26, KK-37 |
| Import: Upload statt Scheduler | Abschnitt „Import (KK-18)“ unten | KK-18 |
| Bauplan (Etappen, Pakete, Reihenfolge) | `rust/docs/bauplan.md` | KK-32 bis KK-37 |

Alle ADRs stehen auf **Akzeptiert** (24.12.2026, Marc: ja zu allen elf Fragen unten).

## Wellen des Neubaus (Reihenfolge bindend)

```mermaid
flowchart LR
    W1[KK-32 Domäne,<br/>Speicher-Adapter,<br/>Domänen-Szenarien] --> W2[KK-33 SQLite-Adapter<br/>auf Django-Schema]
    W2 --> W3[KK-34 Web, Anmeldung,<br/>Sitzung, CSRF, Hüllen]
    W3 --> W4[KK-35 Sync-API, PWA]
    W4 --> W5[KK-36 Oberfläche, CSP]
    W5 --> W6[KK-37 Import, Gate, Image,<br/>Release, Probe, Umschalten]
```

Je Welle erst Domänen-, dann HTTP-Szenarien grün; Commit und Push je grüner Etappe; Merge nach
`main` nur auf Freigabe.

## Stand der Definition of Ready

| Frage | Stand | Wodurch Ja |
|---|---|---|
| 1, 2, 4 | **Ja** | #86 und #87 gemergt 24.12.2026, alle 484 Szenarien grün, kein `@befund` mehr |
| 3, 16 | 3: Nein (KK-19); 16: **Ja** | Django-Admin entfällt (Frage 7) |
| 5 | bewusste Abweichung | Szenarien sind der Maßstab, kein Umbau von `views.py` vorab; KK-17 wird damit hinfällig, solange der Neubau gilt |
| 6, 7, 8 | **Ja** | ADR 0002 akzeptiert |
| 9 | Ja | keine Fremdsysteme außer Import-Ordner und Uhr; der Import-Ordner entfällt mit KK-18 |
| 10 | **Ja** | KK-18: Upload statt Scheduler |
| 11 | **Ja** | ADR 0001 akzeptiert |
| 12 | Plan | Probe in Welle 6, echte Kopie freigegeben (Frage 10) |
| 13 | **Ja** | ADR 0003, ADR 0005 akzeptiert |
| 14 | **Ja** | ADR 0006 akzeptiert |
| 15 | offen | Welle 6 nach L2-rust-dod |
| 17 | **Ja** | `rust/docs/messwerte.md` |
| 18 | **Ja** | Frage 9: karteikarten ist ein aktives Vorhaben |

## Merge #86 und #87 (gemergt 24.12.2026 in der Reihenfolge von Frage 11)

Erledigt: #86 gemergt, dann #87 mit `main` zusammengeführt, `@befund`-Marken entfernt, Gate grün
(194 Tests, 484 Szenarien grün, 0 XPASS), gemergt. Ausgerollt ist noch nichts. Vorbereitung vom
23.12.2026:

- **#86** `test/http-szenarien` (`3e5d3bd`, KK-15) und **#87** `fix/http-befunde-kk20-24` (`702c9de`,
  KK-20 bis KK-24) zielen beide auf `main` und sind unabhängig voneinander; GitHub meldet beide
  `MERGEABLE`.
- **Probe-Merge** (lokal, Wegwerf-Worktree, `main` + #86 + #87): **keine Konflikte**, auch nicht in
  `AGENTS.md`, das beide ändern.
- **Gate** auf dem Probe-Merge: `make dod` grün in 170 s; 194 Tests, dann Szenarien **463 grün,
  21 XPASS** (484). Die 21 XPASS sind genau die `@befund`-Läufe: 12 `anmeldung` (KK-20),
  2 `startseite` (KK-21), 2 `verwaltung` (KK-22), 2 `uebungssets` (KK-23), 3 `sync` (KK-24).
  `xfail` ist nicht strikt, XPASS hält das Gate also nicht an, verdeckt aber künftige Rückfälle.
- **Empfohlene Reihenfolge:** (1) #86 mergen. (2) #87 auf den neuen `main` bringen und darin die
  `@befund`-Marken der 21 Läufe entfernen sowie in `docs/http-szenarien.md` die Befund-Tabelle und den
  Stand („21 Läufe mit `@befund`“) nachziehen; Gate grün. (3) #87 mergen. Danach ist die Pflicht zum
  Kennwortwechsel in der Django-Fassung wirksam, sobald sie ausgerollt wird (Frage 1).
- Bis zu einem Release und Deploy bleibt der Server unverändert.

## Entscheidungen von Marc

Alle elf Fragen **entschieden 24.12.2026 (Marc: ja)**, jeweils wie empfohlen. Wortlaut der Fragen:

1. **Kennwortwechsel-Pflicht:** Soll die Pflicht mit #87 erstmals wirksam werden, sodass Konten mit
   gesetzter Markierung beim nächsten Seitenaufruf ihr Kennwort ändern müssen, und Rust bildet genau
   das ab? → **entschieden 24.12.2026 (Marc: ja)**
2. **302 statt 403:** Soll Rust Lernende auf Verwaltungsrouten wie Django mit 302 auf `/` umleiten
   (403 erst als Verbesserung nach dem Umschalten)? → **entschieden 24.12.2026 (Marc: ja)**
3. **Secure-Marke und CSP:** Soll Rust bewusst abweichen und Sitzungs- und CSRF-Cookie hinter dem Proxy
   mit `Secure` sowie eine CSP `script-src 'self'` ausliefern (Django bleibt ohne)? → **entschieden 24.12.2026 (Marc: ja)**
4. **Lernblöcke für alle sichtbar:** Soll jeder angemeldete Lernende weiter jeden Lernblock öffnen
   können, auch ungewählte (wie heute in Django)? → **entschieden 24.12.2026 (Marc: ja)**
5. **Datenbank:** ADR 0001 annehmen, also SQLite beibehalten (sqlx-sqlite, Schema bleibt
   Django-Eigentum bis zum Umschalten, eigene Tabellen nur `rs_`)? → **entschieden 24.12.2026 (Marc: ja)**
6. **Neuanmeldung und Login-Sperre:** ADR 0002 annehmen, also eigene Sitzungen mit einmaliger
   Neuanmeldung aller Konten beim Umschalten und neue Sperre nach 5 Fehlversuchen für 30 Minuten?
   → **entschieden 24.12.2026 (Marc: ja)**
7. **Django-Admin:** Entfällt `/admin/` in der Rust-Fassung ersatzlos (Pflege über die eigenen
   Verwaltungsseiten)? → **entschieden 24.12.2026 (Marc: ja)**
8. **Chassis:** ADR 0004 annehmen, also Crates per Git-Tag `rust-v0.1.0`, und falls der Tag zu Beginn
   von Welle 3 fehlt, vorübergehend unveränderte Kopien unter `rust/vendor/`? → **entschieden 24.12.2026 (Marc: ja)**
9. **Fokusregel:** Zählt die Migration karteikarten als eines der höchstens zwei aktiven Vorhaben
   (Audit-Frage 18)? → **entschieden 24.12.2026 (Marc: ja)**
10. **Echte Kopie für die Probe:** Darf die Übernahme-Probe vor dem Umschalten zusätzlich an einer
    Kopie der Datenbank aus der Borg-Sicherung laufen (nur lokal, danach gelöscht, nur Zahlen im
    Ergebnis)? → **entschieden 24.12.2026 (Marc: ja)**
11. **Merge-Reihenfolge:** #86 zuerst, dann #87 mit entfernten `@befund`-Marken (wie oben)?
    → **entschieden 24.12.2026 (Marc: ja)**

## Import (KK-18), entschieden 24.12.2026 (Marc)

- **Rust-Fassung:** Der Import-Scheduler (`services/import_scheduler.py`, Thread im Webprozess,
  Ordner `data/import`) **entfällt**, ebenso der Import beim Start (`entrypoint.sh` →
  `import_lerninhalte`). Lerninhalte (JSON nach `docs/input/json/schema/`) kommen per **Upload** auf
  einer Verwaltungsseite (nur `is_staff`), die dieselbe Prüfung und Übernahme wie `json_importer.py`
  ausführt und das Ergebnis anzeigt. Kein Hintergrund-Task, kein Cron.
- `backup_lerninhalte` (JSON-Export) wird kein eigenes Programm: die Sicherung läuft über die Seite
  `/admin-backup/`, die heute schon denselben Exporter nutzt; die Datei-Sicherung bleibt bei Borg.
- `import_lerninhalte` entfällt als Befehl; `csv_import` je Lernblock bleibt wie heute.
- **Django bleibt bis zum Umschalten unverändert** (Scheduler und Befehle laufen weiter).
- Folge für den Probe-Plan: Rust startet keinen Import; das Verbot doppelter Schreiber betrifft nur noch
  den Webprozess.

## Ergebnis der Vorarbeit-Tickets (24.12.2026)

| Ticket | Ergebnis | Wo |
|---|---|---|
| KK-26 | ADR 0001 akzeptiert, echte Kopie für die Probe freigegeben (gezogen erst in Welle 6) | ADR 0001, `uebernahme-probe.md` |
| KK-27 | ADR 0002 akzeptiert (Fragen 1, 2, 3, 6, 7) | ADR 0002 |
| KK-28 | ADR 0003 akzeptiert; KK-38 in Django behoben (PR #89, ausgerollt noch nicht) | ADR 0003 |
| KK-29 | ADR 0004 akzeptiert; Tag `rust-v0.1.0` und Anleitung liegen vor, kein Vendoring | ADR 0004 |
| KK-30 | ADR 0006 akzeptiert; `.dockerignore` der Django-Fassung bleibt (1,5 MB JSON, kein Blocker) | ADR 0006 |
| KK-31 | Doku-PR #88 gemergt | diese Datei, `messwerte.md` |
| KK-32 | Fachregeln Doku gegen Code: Liste in `docs/http-szenarien.md` („Widersprüche“), Intervalle 1/2/4/7/14 gelten; JSON-Import neu als Tests | `tests/test_json_import.py` |
| KK-33 | nichts vorab möglich außer dem Schema-Abzug, der laut ADR 0001 erst beim Bau entsteht | – |
| KK-34 | Routenliste mit Rollen und Statuscodes liegt vor | `docs/http-szenarien.md` („Routentabelle“) |
| KK-35 | Vertrag in `sync.feature`; KK-38 behoben, JS-Test unter `tests/js/` | ADR 0003 |
| KK-36 | CSP-Funde je Vorlage | `rust/docs/vorlagen-csp.md` |
| KK-37 | Import per Upload (KK-18), Fachregeln des Imports als Tests; Befehle und Cron: kein Cron, `import_lerninhalte` nur in `entrypoint.sh`, `backup_lerninhalte` von nichts aufgerufen | Abschnitt „Import (KK-18)“ |

### Fachregeln des JSON-Imports (Maßstab für den Upload)

Festgehalten in `tests/test_json_import.py` (Django gilt):

- Lehrwerk über Name und Band, Einheit über Lehrwerk und Name, Block über Einheit und Name; vorhandene
  werden aktualisiert, nicht verdoppelt.
- Dieselbe Datei (gleicher SHA-256) ein zweites Mal: übersprungen. Ungültige Datei: nichts angelegt,
  Meldung aus `validate_json`.
- **Erneuter Import eines Blocks löscht alle seine Karten und legt sie neu an.** Per CASCADE fallen
  damit der persönliche Leitner-Stand, Lernergebnisse und Übungstest-Zuordnungen dieser Karten weg,
  auch wenn sich der Inhalt nicht ändert. Rust bildet das 1:1 ab; ein schonender Abgleich über den
  Begriff ist Kandidat für `rust/docs/verbesserungen.md` (Frage an Marc).
- Doppelter Begriff in einer Datei: eine Karte mit dem letzten Inhalt, gezählt werden beide.
- Archiv und `ImportLog` gehören zum Ordner-Import; beim Upload entfällt das Verschieben, das Protokoll
  bleibt als Anzeige des Ergebnisses.

## Funde dieser Vorarbeit

- **KK-38:** `sync.js` wertet die Umleitung zur Anmeldeseite als erfolgreiches Hochladen und löscht die
  Offline-Antwort. Beim Umschalten (alle Sitzungen ungültig) träfe das jedes Gerät mit offener
  Warteschlange. Vor dem Umschalten in Django beheben und ausrollen.
- **Docker-Kontext:** kleiner als im Audit angenommen; `.dockerignore` hält Bilder und PDFs schon
  draußen, im Image liegen 1,5 MB JSON (ADR 0006).
- **Inline-Zählung:** 29 `on…`-Handler (3 davon in erzeugtem HTML in `offline-learning.js`), 54
  `style=`, 12 Dateien mit `<script`; die KK-14-Zahlen (26/49) zählen nur `.html`.
- **Chassis:** Stand 24.12.2026 gibt es den Tag `rust-v0.1.0` und die Anleitung
  `docs/rust-dienste-einbinden.md` auf `origin/main` des Chassis; Einbindung per HTTPS, beim Image-Bau
  Token als BuildKit-Secret (ADR 0004). Der Rückfall `rust/vendor/` wird damit nicht gebraucht.
- SQLite unter sqlx ist in der Flotte **nicht belegt** (Nicht-bewiesen-Liste des Skills sinngemäß);
  Funde gehören an KK-33.
