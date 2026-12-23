# karteikarten nach Rust: Vorarbeit (Überblick)

Stand 23.12.2026. Erster Rust-Pilot der Flotte (danach heilkosten, zuletzt kurse-ui). **Nur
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

Alle ADRs stehen auf **Vorgeschlagen**; mit Marcs Antwort werden sie auf „Angenommen“ gesetzt.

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
| 1, 2, 4 | Ja nach Merge von #86 (und #87) | Merge (unten) |
| 3, 16 | Nein | KK-19; Django-Admin: ADR 0002 Nr. 7 |
| 5 | bewusste Abweichung | Szenarien sind der Maßstab, kein Umbau von `views.py` vorab; KK-17 wird damit hinfällig, solange der Neubau gilt |
| 6, 7, 8 | Entwurf | ADR 0002 annehmen |
| 9 | Ja | keine Fremdsysteme außer Import-Ordner und Uhr |
| 10 | Nein | KK-18 |
| 11 | Entwurf | ADR 0001 annehmen |
| 12 | Plan | Probe in Welle 6 |
| 13 | Entwurf | ADR 0003, ADR 0005 |
| 14 | Entwurf | ADR 0006 annehmen |
| 15 | offen | Welle 6 nach L2-rust-dod |
| 17 | **Ja** | `rust/docs/messwerte.md` |
| 18 | offen | Frage 9 unten |

## Merge-Vorbereitung #86 und #87 (geprüft 23.12.2026, nichts gemergt)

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

## Fragen an Marc (je mit ja/nein beantwortbar, Empfehlung in Klammern)

1. **Kennwortwechsel-Pflicht:** Soll die Pflicht mit #87 erstmals wirksam werden, sodass Konten mit
   gesetzter Markierung beim nächsten Seitenaufruf ihr Kennwort ändern müssen, und Rust bildet genau
   das ab? (Empfehlung: ja)
2. **302 statt 403:** Soll Rust Lernende auf Verwaltungsrouten wie Django mit 302 auf `/` umleiten
   (403 erst als Verbesserung nach dem Umschalten)? (Empfehlung: ja)
3. **Secure-Marke und CSP:** Soll Rust bewusst abweichen und Sitzungs- und CSRF-Cookie hinter dem Proxy
   mit `Secure` sowie eine CSP `script-src 'self'` ausliefern (Django bleibt ohne)? (Empfehlung: ja)
4. **Lernblöcke für alle sichtbar:** Soll jeder angemeldete Lernende weiter jeden Lernblock öffnen
   können, auch ungewählte (wie heute in Django)? (Empfehlung: ja)
5. **Datenbank:** ADR 0001 annehmen, also SQLite beibehalten (sqlx-sqlite, Schema bleibt
   Django-Eigentum bis zum Umschalten, eigene Tabellen nur `rs_`)? (Empfehlung: ja)
6. **Neuanmeldung und Login-Sperre:** ADR 0002 annehmen, also eigene Sitzungen mit einmaliger
   Neuanmeldung aller Konten beim Umschalten und neue Sperre nach 5 Fehlversuchen für 30 Minuten?
   (Empfehlung: ja)
7. **Django-Admin:** Entfällt `/admin/` in der Rust-Fassung ersatzlos (Pflege über die eigenen
   Verwaltungsseiten)? (Empfehlung: ja)
8. **Chassis:** ADR 0004 annehmen, also Crates per Git-Tag `rust-v0.1.0`, und falls der Tag zu Beginn
   von Welle 3 fehlt, vorübergehend unveränderte Kopien unter `rust/vendor/`? (Empfehlung: ja)
9. **Fokusregel:** Zählt die Migration karteikarten als eines der höchstens zwei aktiven Vorhaben
   (Audit-Frage 18)? (Empfehlung: ja)
10. **Echte Kopie für die Probe:** Darf die Übernahme-Probe vor dem Umschalten zusätzlich an einer
    Kopie der Datenbank aus der Borg-Sicherung laufen (nur lokal, danach gelöscht, nur Zahlen im
    Ergebnis)? (Empfehlung: ja)
11. **Merge-Reihenfolge:** #86 zuerst, dann #87 mit entfernten `@befund`-Marken (wie oben)?
    (Empfehlung: ja)

## Funde dieser Vorarbeit

- **KK-38:** `sync.js` wertet die Umleitung zur Anmeldeseite als erfolgreiches Hochladen und löscht die
  Offline-Antwort. Beim Umschalten (alle Sitzungen ungültig) träfe das jedes Gerät mit offener
  Warteschlange. Vor dem Umschalten in Django beheben und ausrollen.
- **Docker-Kontext:** kleiner als im Audit angenommen; `.dockerignore` hält Bilder und PDFs schon
  draußen, im Image liegen 1,5 MB JSON (ADR 0006).
- **Inline-Zählung:** 29 `on…`-Handler (3 davon in erzeugtem HTML in `offline-learning.js`), 54
  `style=`, 12 Dateien mit `<script`; die KK-14-Zahlen (26/49) zählen nur `.html`.
- **Chassis:** Die Anleitung `docs/rust-dienste-einbinden.md` existiert noch nicht, auch nicht auf den
  PR-Zweigen #102/#103; das Chassis-Repo ist privat (Git-Zugang beim Image-Bau nötig, ADR 0004).
- SQLite unter sqlx ist in der Flotte **nicht belegt** (Nicht-bewiesen-Liste des Skills sinngemäß);
  Funde gehören an KK-33.
