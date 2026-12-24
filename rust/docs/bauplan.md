# karteikarten nach Rust: Bauplan (Vorschlag)

Stand 24.12.2026, `origin/main` nach PR #90. **Nur Plan:** Der Bau beginnt auf Marcs Wort. Grundlage:
Skills `rust-migration`, `L2-rust-hex`, `L2-rust-web`, `L2-rust-dod`; Entscheidungen und ADRs
0001 bis 0007 (`rust/docs/vorarbeit.md`); Vorbilder SwimManager und FinanceHub (`rust/`).

## Rahmen

- Neubau auf eigenem Zweig `feat/rust` (langlebig), Unterverzeichnis `rust/`, daneben unverändert die
  Django-Fassung. Je grüner Etappe Commit und Push; Merge nach `main` nur auf Freigabe und erst
  zum Umschalten (Umschalt-PR mit `feat!:`, erste Rust-Version **2.0.0**, vorher kein Rust-Release).
- Maßstab sind die **HTTP-Szenarien** (`features/http/`, 484 Läufe) und `tests/test_json_import.py`;
  sie laufen gegen Rust über `KK_BASIS_URL`/`KK_DATENBANK_URL` (`tests/bdd/http/instanz.py`).
- Je Welle ein Unterticket (KK-32 bis KK-37), je Etappe ein Eintrag am Ticket mit Aufwand.
- Eigenes `CARGO_TARGET_DIR` je Worktree (`~/.cache/cargo-target/karteikarten-<zweig>`).

## Workspace (Zielbild)

```
rust/
  Cargo.toml  rust-toolchain.toml  clippy.toml  deny.toml  werkzeuge.env  cliff.toml  Dockerfile
  domain/                 # Regeln, Ports, Newtype-Ids; src/anwendung/ + fassade.rs
  adapter/db-memory/      # Speicher-Adapter, nur hinter Feature `demo`
  adapter/db-sqlite/      # sqlx (SQLite) auf dem Django-Schema, migrations/ nur für rs_-Tabellen
  adapter/web/            # axum, askama, Bootstrap lokal, PWA-Dateien, CSP
  adapter/umwelt-test/    # Uhr und Zufall fest für Tests
  app/                    # Konfiguration, Verdrahtung, `karteikarten --health`
  tests/szenarien/        # anwendungsfaelle.rs, vertraege.rs, domaene.rs (cucumber)
  scripts/                # arch.sh, szenarien-stempel.sh, image_rauchtest.sh, release.sh
  docs/                   # dieser Plan, Stand, verbesserungen.md
```

Chassis per Tag `rust-v0.1.0` (ADR 0004): `chassis-zugang`, `chassis-csrf`, `chassis-sitzung`,
`chassis-web`; Einbindung nach `chassis/docs/rust-dienste-einbinden.md` (HTTPS, `allow-git`).
Kein `mail-*`, kein Fremdsystem-Adapter: karteikarten hat keine Fremdsysteme (Frage 9), der
Import-Ordner entfällt mit KK-18.

## Wellen und Etappen

```mermaid
flowchart LR
    W0[W0 Gerüst<br/>Gate leer grün] --> W1[W1 KK-32<br/>Domäne + Speicher]
    W1 --> W2[W2 KK-33<br/>db-sqlite]
    W2 --> W3[W3 KK-34<br/>Web, Anmeldung]
    W3 --> W4[W4 KK-35<br/>Sync, PWA]
    W3 --> W5[W5 KK-36<br/>Oberfläche]
    W4 --> W6[W6 KK-37<br/>Upload, Image,<br/>Probe, Umschalten]
    W5 --> W6
```

| Welle | Etappen | Grün heißt |
|---|---|---|
| **W0 Gerüst** (zu KK-32) | Workspace, Toolchain, Lints, `deny.toml` mit `allow-git`, `werkzeuge.env`, `arch.sh`, Make-Ziele mit Präfix `rust-` (`rust-schnell`, `rust-run`, `rust-szenarien`, `rust-sqlx-cache`), `make dod` ruft das Rust-Gate mit; pre-commit und pre-push | `make dod` grün mit leerer Domain |
| **W1 Domäne** (KK-32) | 1a Begriffe und Ids (Schulfach, Jahrgangsstufe, Lehrwerk, Einheit, Lernblock, Karte, Test, Benutzer); 1b Leitner (5 Stufen, Intervalle **1/2/4/7/14** wie Code), Antwortprüfung (`services/antwortpruefung.py`), Lernmodi; 1c Kartenauswahl, Kombiniertes Lernen, Übungssets (fremder Test 404); 1d Statistik (Erstversuchsquote, Tages-/Globalstatistik); 1e Blockauswahl, Profil; 1f JSON-Import als Anwendungsfall (Regeln aus `test_json_import.py`; **nach KK-40 nicht 1:1:** Abgleich per Begriff, Lernstand bleibt, gebaut in W5 5f) | Domänen-Szenarien je Paket grün gegen `db-memory`; `cargo tree -p karteikarten-domain` ohne sqlx/axum/tokio |
| **W2 SQLite** (KK-33) | 2a Schema-Abzug (`manage.py migrate` + `.schema`) als Testgrundlage im Repo, Wächter gegen neue Django-Migrationen; 2b lesende Ports; 2c schreibende Ports, je Anwendungsfall eine Transaktion; 2d Vertragstests Speicher gegen SQLite (Django-Formate: Zeit als UTC-Text, 0/1, `LIKE`, Umlaut-Sortierung) | jede Port-Methode in einem Vertragsfall, beide Adapter grün |
| **W3 Web** (KK-34) | 3a Rahmen, `/health/`, Fehlseiten, Sicherheits-Header; 3b Anmelden/Abmelden, `rs_sitzung`, Login-Sperre, Kennwortwechsel mit Pflicht-Weiche; 3c CSRF wie Django; 3d leere Seitenhüllen aller 70 Routen mit Statuscodes aus `rollen.feature` | `oeffentlich`, `anmeldung`, `rollen`, `sicherheit` grün gegen Rust (Abweichungen nur Sperre, Secure, CSP, je Fassung gekennzeichnet) |
| **W4 Sync, PWA** (KK-35) | 4a `api/sync/pull`, `api/sync/push`, `api/karte/<id>/antwort/`; 4b `/sw.js` (neuer Cache-Name, `no-cache`), Manifest, JS mit KK-38-Fix, Bootstrap aus `/static/` | `sync.feature`, PWA-Hüllen grün; `tests/js/` grün gegen die übernommenen Dateien |
| **W5 Oberfläche** (KK-36) | in Paketen nach `rust/docs/vorlagen-csp.md`: 5a Startseite, Profil, Fortschritt; 5b Lernen und Kombiniert; 5c Übungssets; 5d Verwaltung (Blöcke, Karten, CSV-Import, Bücher, Kapitel); 5e Benutzer und Sicherung; 5f JSON-Upload-Seite (KK-18) mit Vorschau und Bestätigung, Abgleich per Begriff (KK-40) | alle HTTP-Szenarien grün; Routentest „kein Inline-Skript, kein `style=`, kein `on…=`“; Sichtprüfung 360 px |
| **W6 Betrieb** (KK-37) | 6a Dockerfile (Kontext `rust/`, cargo-chef, Nicht-Root, `HEALTHCHECK`, Chassis-Token als BuildKit-Secret), Rauchtest; 6b `release.sh` + `cliff.toml`, `app-info.yml` `version_source: Cargo.toml`, `ship.sh` für Rust (INFRA-515); 6c Übernahme- und Rückweg-Probe nach `uebernahme-probe.md`, erst synthetisch, dann an der freigegebenen Borg-Kopie; PWA-Probe; 6d Messwerte nachher; 6e Umschalt-Checkliste, Termin mit Marc | Probe ohne Unterschiede, Rückweg geprobt, DoR-Fragen 12 und 15 Ja |

W4 und W5 hängen beide nur an W3 und können in zwei Worktrees nebeneinander laufen; W6 erst nach
beiden.

## Bewusste Abweichungen von den Skills

| Skill-Regel | Hier | Grund |
|---|---|---|
| Postgres, `db-postgres` (L2-rust-hex) | `db-sqlite` | ADR 0001 |
| `sqlx::query!` mit `.sqlx/`-Cache, geprüft beim Bauen | **offen, in W2 zu entscheiden:** `query!` gegen eine aus dem Schema-Abzug erzeugte SQLite-Datei (Cache wie Vorgabe) oder Laufzeit-SQL mit Bindeparametern (ADR 0001, wie FinanceHub E-P4) | SQLite unter sqlx ist in der Flotte nicht belegt; Empfehlung: `query!`, wenn der Cache gegen die Datei aus dem Schema-Abzug stabil ist |
| Datenbanktests gegen Wegwerf-Postgres in Docker (`rust-szenarien`) | Wegwerf-SQLite-Datei, kein Docker nötig | SQLite ist eine Datei; Vertragstests können deshalb in `dod` laufen |
| Tailwind per Standalone-CLI, HTMX (L2-rust-web) | Bootstrap 5.3.2 lokal, kein HTMX | ADR 0005: Oberfläche 1:1 |
| Kein Node im Dienst | Node nur im Gate für `tests/js/` | KK-38-Test; im Image kein Node |

## Risiken (Nicht-bewiesen-Liste)

- SQLite mit sqlx und Django-Formaten: erster Fall in der Flotte; Funde an KK-33.
- Bootstrap statt Tailwind: kein Klassen-Wächter nötig, aber auch keine Vorlage aus SwimManager.
- PWA-Wechsel des Service Workers: nur geplant, nicht geprobt (W6).
- Aufwand: SwimManager-Werte je 1.000 Zeilen sind übertragbar (karteikarten 5.957 Zeilen Python),
  die Oberfläche (41 Vorlagen, 29 Handler) ist der größte Posten.

## Offen für Marc

- Startfreigabe für W0/W1 (der Bau beginnt nicht ohne sie).
- ~~In W1f: Lernstand beim erneuten Import verwerfen?~~ Entschieden 24.12.2026 (KK-40): nein, Abgleich
  per Begriff, gebaut in W5 5f.
