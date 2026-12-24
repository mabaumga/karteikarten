# Betrieb der Rust-Fassung

Stand 24.12.2026 (W6, KK-37, KK-41). **Vorbereitet, nicht ausgeführt:** Es gibt kein Rust-Release,
keinen Tag, kein gepushtes Image und keine Änderung auf Unraid. Der Umschalt-PR liegt als Entwurf
gegen `main` (Zweig `feat/rust-umschalten`), `deploy-lokal.sh` ist für Rust vorbereitet (INFRA-515).
Den Termin legt Marc fest (KK-37). Vorbild: SwimManager `rust/docs/betrieb.md`, FinanceHub
`rust/docs/release-weg.md`.

## Umgebung

Der Dienst liest seine Einstellungen nur aus der Umgebung. Eine fehlende Pflichtvariable bricht den
Start ab (der Rauchtest prüft das).

| Variable | Pflicht | Bedeutung | Wert auf Unraid |
|---|---|---|---|
| `KK_DATENBANK_URL` | ja | `sqlite:///pfad`, die Datei der Django-Fassung | `sqlite:///app/data/db.sqlite3` |
| `KK_GEHEIMNIS` | ja (praktisch) | Ableitung des CSRF-Geheimnisses (E6); fehlt es, gilt es nur bis zum Neustart und offene Formulare scheitern danach mit 403 | neuer Zufallswert in der `.env` (nicht `SECRET_KEY` von Django) |
| `KK_HINTER_PROXY` | nein | Vorgabe `ja`: `Secure` an den Cookies, Adresse aus `X-Forwarded-For` (Login-Sperre) | `ja` (Cloudflare-Tunnel mit TLS) |
| `KK_ADRESSE` | nein | im Image `0.0.0.0:8000` | – |
| `KK_SICHERUNG` | nein | Verzeichnis der Sicherungen (`/admin-backup/`), im Image `/app/data/backup` | wie Django (`data/backup`) |
| `KK_LOGDATEI` | nein | Protokoll als JSON-Zeilen für die Systemseite „Logs“, im Image `/app/data/logs/karteikarten.log` | im Datenvolumen, damit es Neuanlagen überlebt |
| `HEALTH_DEEP_TOKEN` | nein | Bearer-Token für `/system/status.json`; ohne bleibt der Endpunkt zu (403) | nur wenn ein Monitor ihn braucht |
| `KK_KENNWORT_RUNDEN` | nein | Runden neuer Kennwort-Hashes, Vorgabe wie Django 1.500.000 | – |
| `KK_GIT_SHA`, `KK_BUILD_TIMESTAMP` | nein | setzt das Image aus den Build-Argumenten; die Systemübersicht zeigt sie | – |

Von Django entfallen `SECRET_KEY`, `DEBUG`, `ALLOWED_HOSTS`, `KARTEIKARTEN_IMPORT_DIR`,
`KARTEIKARTEN_ARCHIVE_DIR`, `KARTEIKARTEN_IMPORT_INTERVAL` (kein Import-Ordner, kein Scheduler,
KK-18) und der `entrypoint.sh` mit `migrate` und `import_lerninhalte`. Die Volumes `import` und
`archive` braucht Rust nicht mehr; sie bleiben bis zum Ende des Rückwegs liegen.

Befehle: `karteikarten` (Server), `karteikarten --health` (Docker-HEALTHCHECK, `/health/` muss 200
sein), `karteikarten --version`.

## Protokoll

- Seit KK-42 schreibt `chassis-logs` (Chassis `rust-v0.4.0`) über `tracing`: jede Zeile geht auf stderr
  (`docker logs`) und als JSON-Zeile (`timestamp`, `level`, `target`, `fields.message`, UTC) in
  `KK_LOGDATEI`. Nicht blockierend (Schreibfaden, beschränkte Warteschlange; bei Überlauf wird gezählt
  und gewarnt), rotiert bei `KK_LOG_HOECHSTENS_MB` (Vorgabe 10) und beim Tageswechsel, `KK_LOG_AUFBEWAHREN`
  Dateien (Vorgabe 5, `karteikarten.log.1` …), Stufe `KK_LOG_STUFE` (Vorgabe `info`). Geheimnisse
  (Bearer, Zugangs-URLs, Felder wie `token`) sind geschwärzt. Ist die Datei nicht beschreibbar, geht alles
  nach stderr, mit einer Meldung, warum. Heute schreibt der Dienst Start, Warnungen beim Start und jeden
  Fehler 500; keine Zeile je Anfrage. Die Seite „Logs“ unter `/system/logs` liest die Datei
  (`DateiTail`); der Test `protokoll::tests` schreibt über `tracing` und liest so.
- Rechte: `/app/data` gehört im Image dem Nutzer 10001; liegt das Datenvolumen als Bind-Mount auf dem
  Host, muss `data/logs` (oder `data`) diesem Nutzer gehören: `chown -R 10001 <data>`.
- Die Datei liegt im Datenvolumen (`/app/data/logs/`). Damit bleibt sie bei einer Neuanlage des
  Containers erhalten (Regel der Flotte).

## Systemseiten (KK-41)

`/system` (Übersicht), `/system/changelog`, `/system/logs`, `/system/status`, `/system/umgebung`,
`/system/status.json`; nur Mitarbeiter (E11). Eingang: „Mehr“ → Verwaltung → System. `/health/`
bleibt beim Django-Vertrag. Das Feld `degraded_details` des Chassis kommt neu dazu (Widerspruch
Nr. 30). Die Uptime-Kuma-Monitore lesen nur `status`.

## Image

| Was | Wert |
|---|---|
| Dockerfile | `Dockerfile` an der Wurzel (bis zum Umschalt-PR `rust/Dockerfile`), Kontext **Wurzel** des Repos (`.dockerignore`: nur `rust/` und `CHANGELOG.md`) |
| Bau | `rust/scripts/docker-bau.sh` (Toolchain aus `rust-toolchain.toml`, cargo-chef aus `werkzeuge.env`, Chassis-Token aus `gh auth token` als BuildKit-Secret `gh_token`) |
| Etikett vor dem Umschalten | `ghcr.io/mabaumga/karteikarten:rust-<version>-probe`: fällt mit keinem Django-Etikett zusammen und wird **nie gepusht** |
| Nutzer | 10001, nicht root; `HEALTHCHECK` über `karteikarten --health` |
| Rauchtest | `rust/scripts/image_rauchtest.sh <image>`: ohne Datenbank Abbruch, `HEALTHCHECK` healthy, `/health/` 200 mit der Version des Labels, nicht root, Logdatei entsteht, CSP und `nosniff`, `/system` verlangt Anmeldung |
| Secret | Das Token steht in keiner Schicht (`docker history` geprüft, 0 Treffer). Die URL-Umschreibung gilt nur in den zwei RUN-Schritten |

## Release-Weg

| Was | Django heute | Rust (vorbereitet) |
|---|---|---|
| Version | `pyproject.toml`/`__init__.py`, semantic-release | `[workspace.package] version` in `rust/Cargo.toml`, Platzhalter `0.1.0` bis zum Umschalten |
| Werkzeug | `make release` (semantic-release) | `rust/scripts/release.sh` (git-cliff 2.14.2 + `cargo set-version`), Konfiguration `rust/cliff.toml` |
| Tag | `vX.Y.Z`, zuletzt `v1.6.1` | **dieselbe Reihe** `v[0-9]*`; der Umschalt-PR mit `feat!:` ergibt `v2.0.0` |
| Trockenlauf | `make release-dry-run` | `rust/scripts/release.sh --dry-run` (heute `1.6.2`: auf `feat/rust` liegen `fix`-Commits seit `v1.6.1`) |
| Sperre | – | `release.sh` bricht ab (Exit 2), solange `pyproject.toml` `[tool.semantic_release]` enthält. Zwei Werkzeuge an einer Reihe würden Versionen doppelt vergeben |
| `CHANGELOG.md` | semantic-release | git-cliff setzt den neuen Abschnitt vor den Bestand; der Changelog ist ins Binary eingebettet (Systemseite) |

### Was am Umschalt-PR zu tun ist (außerhalb `rust/`)

Umgesetzt im Entwurfs-PR `feat/rust-umschalten` (24.12.2026), Punkte 1 bis 7. Dazu: `entrypoint.sh`,
`requirements-release.txt` und `.github/workflows/release.yml` (semantic-release) entfernt,
Dependabot um `cargo` ergänzt, pre-commit lässt Bootstrap und Icons unverändert, Doku (`AGENTS.md`,
`docs/STACK.md`, `docs/KI_IMPORT_ANLEITUNG.md`). Die Django-Fassung (`src/`, `manage.py`,
`tests/test_*.py`) bleibt als Archiv bis zum Ende des Rückwegs: Der Schema-Wächter
(`adapter/db-sqlite/tests/schema_waechter.rs`) liest ihre Migrationen, `pwa_js` ihre JS-Dateien,
und `uebernahme_probe.py` startet sie. Entfernen ist ein eigenes Ticket nach dem Umschalten.

1. `pyproject.toml`: `[tool.semantic_release]` entfernen (bzw. die Python-Fassung ganz). Damit fällt
   die Sperre in `release.sh`.
2. Wurzel-`Makefile`: `release` → `rust/scripts/release.sh`, `release-dry-run` →
   `rust/scripts/release.sh --dry-run`. Dazu `docker-build` → `rust/scripts/docker-bau.sh`
   und `image-rauchtest`. `ship.sh` verlangt beide Release-Ziele.
3. Image an die Wurzel: `Dockerfile` an der Wurzel durch `rust/Dockerfile` ersetzen (der Kontext ist
   schon die Wurzel) und `rust/Dockerfile.dockerignore` als `.dockerignore` übernehmen. Sonst baut
   `deploy-lokal.sh` weiter das Django-Image.
4. `scripts/image_rauchtest.sh` an der Wurzel, die `rust/scripts/image_rauchtest.sh "$@"` aufruft.
   `deploy-lokal.sh` führt sie vor dem Laden auf den Server aus.
5. `app-info.yml`: `stack: rust`, `version_source: rust/Cargo.toml`. `deployment.image` und
   `container` bleiben. Die `notes` passen (kein Auto-Import mehr). Das Feld `system_menu` geht auf
   `ok`.
6. `docker-compose.yml` (Beispiel im Repo) auf die Variablen oben umstellen.
7. Titel des Squash-Commits `feat!: Karteikarten läuft als Rust-Dienst` → `ship.sh` erzeugt `v2.0.0`.

### Was `ship.sh` / `deploy-lokal.sh` für Rust brauchen (INFRA-515)

A bis C und E sind im infrastruktur-Repo umgesetzt (INFRA-515, 24.12.2026); D bleibt offen, weil
der Umschalt-PR das Dockerfile an die Wurzel legt. Ohne diese Punkte scheiterte der erste Rust-Deploy:

- **A. Token für privates Cargo-Git.** `deploy-lokal.sh` reicht `--secret id=gh_token` nur weiter,
  wenn `requirements*.txt` oder `pyproject.toml` `git+https://github.com` enthält. Für Rust muss
  dieselbe Prüfung auch `rust/Cargo.toml` (bzw. `Cargo.toml`) auf `git = "https://github.com/`
  ansehen. Sonst scheitert `cargo chef cook` mit „could not read Username“. Vorschlag: `grep -qs
  'git = "https://github.com' "$REPO"/Cargo.toml "$REPO"/rust/Cargo.toml` in dieselbe Bedingung.
- **B. Version als Build-Argument.** `deploy-lokal.sh` reicht `GIT_SHA` und `BUILD_TIMESTAMP`, aber
  nicht `VERSION`. Das Label `org.opencontainers.image.version` bliebe `0.0.0`. Vorschlag:
  `BAU+=(--build-arg "VERSION=${RELEASE#v}")`, wenn ein Release-Tag am Stand liegt.
- **C. Versionsprüfung nach `version_source`** statt fest `pyproject.toml` (wie FinanceHub-Vorschlag
  A), sonst fehlt die Prüfung beim Rust-Dienst.
- **D. Optional:** `deployment.dockerfile` / `deployment.build_context` in `app-info.yml`
  auswerten. Dann kann `rust/Dockerfile` bleiben, wo es ist (statt Punkt 3 oben).
- **E. Werkzeug-Argumente.** Das Dockerfile hat `RUST_TOOLCHAIN` und `CARGO_CHEF_VERSION` bewusst
  ohne Vorgabe. `deploy-lokal.sh` liest sie aus `rust-toolchain.toml` bzw. `werkzeuge.env` (an der
  Wurzel oder unter `rust/`), sonst bricht schon `FROM rust:-slim-bookworm` ab.

## Umschalt-Checkliste (Django → Rust)

**Vorher (ohne Termin möglich):**

- [x] Übernahme- und Rückweg-Probe synthetisch grün (`rust/scripts/uebernahme_probe.py`, siehe
  `uebernahme-probe.md`, Ergebnis in `messwerte.md`).
- [ ] Probe an der freigegebenen Borg-Kopie (Frage 10). Die Kopie zieht Marc oder ein Lauf mit
  Borg-Zugang. Sie wird nur lokal in einem Wegwerf-Ordner benutzt. Das Skript braucht dafür noch
  `--kopie` (die Saat-Namen fehlen in echten Daten; zu bauen, sobald die Kopie da ist).
- [ ] PWA-Probe an einem echten Gerät (installierte PWA gegen Django, offline antworten, umschalten,
  online gehen; `uebernahme-probe.md` Schritt 5).
- [x] INFRA-515: Punkte A bis C (und E) im infrastruktur-Repo.
- [x] Umschalt-PR vorbereitet (Entwurf, Zweig `feat/rust-umschalten`), Gate, Image-Bau und
  Rauchtest grün.
- [ ] Umschalt-PR nach `main` (Marc und Claude gemeinsam, Squash-Titel mit `feat!:`); vorher
  `feat/rust` (etwa `chassis-logs`) in den Zweig nachziehen und das Gate wiederholen.
- [ ] `.env` des Compose-Projekts `Karteikarten` auf Unraid: `KK_DATENBANK_URL`, `KK_GEHEIMNIS`
  (neu erzeugt), `KK_HINTER_PROXY=ja`, `KK_LOGDATEI` und `KK_SICHERUNG` wie oben.
- [ ] Termin mit Marc. Alle Konten melden sich danach einmal neu an (eigene Sitzungen
  `rs_sitzung`, die Django-Sitzung gilt in Rust nicht; in der Probe geprüft). Die Kinder brauchen
  ihr Kennwort, und jemand sollte erreichbar sein.

**Umschalten (Reihenfolge; nie zwei Fassungen auf derselben Datei):**

1. Borg-Sicherung `karteikarten` auslösen und den Archivnamen notieren (Rückweg Stufe 2).
2. Django-Container stoppen (`docker compose down` im Projekt `Karteikarten`). Danach prüfen:
   `docker ps` zeigt keinen Container auf dem Volume.
3. **Dateirechte:** Die Django-Fassung lief als root. Die Datei und `data/` gehören deshalb root. Rust
   läuft als 10001: `chown -R 10001:10001 /mnt/user/appdata/karteikarten/data` (oder der Pfad aus
   der Compose-Datei). Ohne diesen Schritt startet Rust, kann aber nicht schreiben. Der
   `HEALTHCHECK` bleibt dabei grün, weil er nur liest. Django als root liest und schreibt danach
   weiter (Rückweg).
4. Compose auf die Variablen oben umstellen (`KK_DATENBANK_URL`, `KK_GEHEIMNIS`, `KK_HINTER_PROXY`;
   `command:`/`entrypoint:` und die Volumes `import`/`archive` aus dem Dienst nehmen), dann
   `ship.sh ~/git/karteikarten`
   (Release `v2.0.0`, Bau, Rauchtest, Laden, `up -d`, `/health/.version` = `2.0.0`).
5. Prüfen: `/health/` von außen 200. Anmelden als Mitarbeiter: `/system` zeigt Version `2.0.0`,
   die Datenbank ist „healthy“, und unter `/system/logs` steht die Startzeile. Eine Lernende meldet
   sich an, beantwortet eine Karte, und die Fortschrittsseite zählt sie.
6. Prüfen: genau ein Container mit dem Volume `data/` (`docker ps`).
7. PWA: Auf einem Gerät die App öffnen. Der neue Service Worker (`karteikarten-rs-v1`) übernimmt.
   Nach der Neuanmeldung lädt die Warteschlange hoch.
8. Tickets nachziehen (KK-37, KK-41 → Done erst, wenn live).

## Rückweg

**Stufe 1 (Daten gut, Rust soll weg):**

1. Rust-Container stoppen.
2. Compose auf das letzte Django-Image (`v1.6.x`) und die alten Variablen zurück, `up -d`. Django
   läuft als root und liest und schreibt die Datei trotz `chown`. `migrate` beim Start ist ein No-op:
   Rust ändert das Django-Schema nie, und die `rs_`-Tabellen stören `migrate` nicht (geprobt).
3. Daten aus der Rust-Zeit bleiben gültig (gleiches Schema, Zeilen in der Probe gleich). Alle melden
   sich erneut an. Die alten Django-Sitzungen von vor dem Umschalten gelten wieder, solange sie
   nicht abgelaufen sind (geprobt).
4. Der Django-Worker ersetzt den Rust-Worker (ADR 0003).

**Stufe 2 (Datei beschädigt):** die in Schritt 1 notierte Borg-Sicherung zurücklegen. Dabei gehen
die Änderungen seit dem Umschalten verloren.

Die `rs_`-Tabellen (`rs_sitzung`, `rs_sitzung_benutzer`) bleiben nach dem Rückweg liegen. Sie
löschen sich nicht von selbst. Gelöscht wird nur auf ausdrückliche Ansage.
