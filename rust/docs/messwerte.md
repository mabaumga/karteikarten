# Messwerte der Ausgangsfassung (Audit Frage 17, ADR 0007)

Stand 23.12.2026 (KK-31), Django-Fassung `origin/main` `1cc1381` (v1.6.1). Lokal gemessen auf dem
Desktop (12 Kerne, 30 GiB, Docker 29.10), nichts sonst lief bei den Zeitmessungen. Keine
Produktionsdaten; Speicher im Betrieb ist **nicht** gemessen.

## Code

| Größe | Django | Rust | Wie |
|---|---|---|---|
| Python in `src/` ohne Migrationen und Tests | **5.957 Zeilen** (`views.py` 2.589, `models.py` 744) | – | `find src -name '*.py' -not -path '*/migrations/*' -not -path '*/tests/*' \| xargs cat \| wc -l` |
| Tests (pytest, Django-Client) | 1.926 Zeilen, 165 Tests | – | `find tests -name '*.py'` |
| HTTP-Szenarien (PR #86) | 15 Feature-Dateien, 483 Szenarien plus Wächter | – | Audit |
| Vorlagen | 41 HTML, 4.368 Zeilen | – | `templates/` |
| JavaScript (PWA) | 1.066 Zeilen in 4 Dateien | – | `templates/**/*.js` |
| Routen | 70 `path(...)` plus `/admin/` | – | `src/karteikarten/urls.py` |
| Abhängigkeiten (Laufzeit) | Django 6.1.4, gunicorn, whitenoise, asgiref, sqlparse, packaging | – | `requirements.txt` |

## Gate

| Schritt | Django | Rust | Wie |
|---|---|---|---|
| `make dod` auf `main`, frisch | **172 s** Wanduhr (Testschritt 164 s, 165 Tests), Spitze 284 MiB RSS | – | `/usr/bin/time -v make dod` im neuen Worktree |
| `make dod` auf `main`, warm | Testschritt **96 s** (165 Tests) | – | zweiter Lauf, gleicher Stand plus Doku |
| `make dod` mit #86 und #87 (Probe-Merge) | **170 s** (194 Tests in 134 s, dann 463 Szenarien grün und 21 XPASS in 27 s) | – | Probe-Merge, nicht auf `main` |

Der Testschritt streut stark mit dem Zustand des Worktrees: frisch (erster Lauf nach dem Anlegen
der `.venv`, ohne `.pyc`) 164 s, ein späterer Lauf auf demselben Stand 96 s. Die Szenarien selbst
brauchen 27 s. Für den Vergleich mit Rust gilt deshalb: beide Fassungen frisch **und** warm messen
und beide Werte nennen.

## Image

| Größe | Django | Rust | Wie |
|---|---|---|---|
| Image | **199 MB** (`docker image inspect`, 199.344.414 Byte) | – | `docker build --no-cache -t karteikarten:messung-1cc1381 .` |
| davon Basis | `python:3.15-slim` 147 MB | – | |
| `/app` im Image | 7,8 MB (`staticfiles` 5,2 MB, `docs` 1,5 MB JSON, `src` 1 MB) | – | `du -sh` im Container |
| Python-Pakete | 69 MB (`site-packages`) | – | |
| Bauzeit ohne Cache | 20 s (Basis-Image lag lokal vor) | – | |

`docs/input` (128 MB) liegt **nicht** im Image; `.dockerignore` schließt Bilder und PDFs aus
(ADR 0006).

## Speicher und Antwortzeit

Verfahren: Container aus dem Mess-Image mit leerem `data/` (Migration beim Start, kein Inhalt),
`DEBUG=false`, gunicorn mit 2 Workern wie in Betrieb, Import-Scheduler läuft mit. Bereit nach 4 s
(`/health/` 200). 15 s Leerlauf, dann 600-mal nacheinander `/health/` und `/login/` (ein Client,
1.200 Aufrufe), Speicher aus `docker stats` laufend abgetastet.

| Größe | Django | Rust |
|---|---|---|
| Speicher im Leerlauf | **86,4 MiB** | – |
| Speicher unter Last (Spitze) | **90,4 MiB** | – |
| Speicher danach | 88,2 MiB | – |
| 1.200 Aufrufe | **12,0 s** (≈ 10 ms je Aufruf) | – |

Mit echten Daten und angemeldeten Seiten (Lernen, Statistik) liegen die Werte höher; der Vergleich mit
Rust muss deshalb mit derselben Saat und denselben Aufrufen laufen (Probe-Plan,
`rust/docs/uebernahme-probe.md`).

## Wiederholen

```sh
git worktree add ../karteikarten-messung origin/main   # eigener Stand, eigene .venv
/usr/bin/time -v make dod
docker build --no-cache -t karteikarten:messung-<sha> .
docker run -d --name kk-messung -p 127.0.0.1:18765:8000 -e DEBUG=false \
  -e ALLOWED_HOSTS=127.0.0.1,localhost -e SECRET_KEY=<wegwerf> karteikarten:messung-<sha>
# 15 s warten, dann Last und docker stats wie oben; danach: docker rm -f kk-messung
```

## Zwischenstand Rust (Welle 1, 24.12.2026)

Nur Gate und Code, noch kein Server und kein Image. Gemessen auf demselben Desktop, nichts sonst lief.

| Größe | Rust (Stand W1, Zweig `feat/rust`) | Wie |
|---|---|---|
| Rust-Code unter `rust/` | 6.141 Zeilen (Domain 3.795, Speicher 667, Test-Umwelt 87, Szenarien und Verträge 1.555, app 37) | `find rust -name '*.rs' \| xargs wc -l` |
| Domänen-Szenarien | 7 Feature-Dateien, 540 Zeilen, 89 Szenarien, 824 Schritte | `features/domaene/` |
| Tests | 20 Unit-Tests der Domain, 7 Vertragsfälle (alle 28 Port-Methoden) | `cargo test` |
| `make rust-dod` frisch | **29 s** Wanduhr, Spitze 565 MiB RSS | leeres `CARGO_TARGET_DIR` |
| `make rust-dod` warm | **2,0 s** | zweiter Lauf |

## Zwischenstand Rust (Welle 2 und 3, 24.12.2026)

Gemessen auf demselben Desktop, warmes `CARGO_TARGET_DIR`, nichts sonst lief.

| Größe | Rust (Stand W3) | Wie |
|---|---|---|
| Rust-Code unter `rust/` | 10.123 Zeilen (neu: `db-sqlite`, `web`, `umwelt-system` zusammen 3.165) | `find rust -name '*.rs' \| xargs wc -l` |
| Vertragstests | 10 Fälle je Adapter, Speicher und SQLite (20 Tests), 36 Port-Methoden | `cargo test --test vertraege` |
| HTTP-Szenarien gegen Rust | 235 grün, 6 `@nur_django` (`oeffentlich`, `anmeldung`, `rollen`, `sicherheit`) in 12,4 s | `rust/scripts/http-szenarien.sh` |
| `make rust-dod` warm | **10,7 s** (W2 nach neuen Abhängigkeiten: 32 s) | `/usr/bin/time` |
| `make rust-szenarien` warm | **25 s** (alle Tests, Vertragstests, HTTP-Szenarien) | `/usr/bin/time` |
| Bau mit `query!` gegen Laufzeit-SQL | frisch +4,3 s, inkrementell 0,3 s statt 0,6 bis 1,3 s | Probe, `entscheidungen.md` E1 |

## Rust vor dem Umschalten (Welle 6, 24.12.2026)

Gemessen auf demselben Desktop, nichts sonst lief bei den Zeitmessungen. Stand `feat/rust-w6`
(Systemseiten KK-41, Image, Probe). Keine Produktionsdaten: Speicher und Antwortzeit gelten für eine
leere Datei aus dem Schema-Abzug, wie die Django-Messung oben.

| Größe | Django | Rust | Wie |
|---|---|---|---|
| Rust-Code unter `rust/` | – | 23.312 Zeilen `.rs` | `find rust -name '*.rs' \| xargs cat \| wc -l` |
| Image | 199 MB | **88,2 MB** (88.232.879 Byte, Basis `debian:bookworm-slim` 74,9 MB) | `docker image inspect` auf `rust-0.1.0-probe` |
| Bauzeit ohne Bau-Cache | 20 s | **149 s** (cargo-chef-Installation, Abhängigkeiten, Release-Bau; Basis-Images lagen vor) | `rust/scripts/docker-bau.sh` |
| Bereit nach dem Start | 4 s | **< 0,1 s** (`/health/` 200) | `docker run`, dann `/health/` abfragen |
| Speicher im Leerlauf | 86,4 MiB | **2,0 MiB** | `docker stats`, 15 s nach dem Start |
| Speicher unter Last (Spitze) | 90,4 MiB | **4,0 MiB** | 600-mal `/health/` und `/login/` |
| Speicher danach | 88,2 MiB | 2,7 MiB | |
| 1.200 Aufrufe | 12,0 s | **6,2 s** (der Großteil ist der Start von `curl` je Aufruf) | ein Client, nacheinander |
| `make dod` (Rust-Gate) warm | 96 bis 172 s (Python) | **59 s** (nach Code-Änderung; 83 s nach dem Heben des Chassis-Pins), Spitze 648 MiB RSS | `/usr/bin/time` |
| `make rust-szenarien` warm | – | **51 bis 55 s** (alle Tests, Vertragstests, 478 HTTP-Szenarien in 18 s, UI-Wächter) | `/usr/bin/time` |
| Übernahme-Probe (synthetisch) | – | 0 Unterschiede: 129 Lesungen je Fassung (126 in Rust, `/system` gibt es nur dort), Rückweg gleich, 12 Schreibschritte, jede Zeile aller 25 Tabellen samt `sqlite_sequence` gleich | `rust/scripts/uebernahme_probe.py` |
| Import-Dateien | – | 10 von 10 Dateien unter `docs/input/json/` bestehen die strenge Prüfung (Widerspruch Nr. 25) | `domain/tests/importdateien.rs` |

Die Probe fand drei Abweichungen, die vor dem Messen behoben wurden: Das CSRF-Geheimnis wurde nach der
Anmeldung nicht gedreht (Nr. 31). Upserts verbrauchten Ids (Nr. 32). Die Reihenfolge der Cookies bei
der Anmeldung stimmte nicht.

Frisch gemessen (leeres `CARGO_TARGET_DIR`): siehe Nachtrag unten, falls vorhanden.
