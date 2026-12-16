# Changelog

Alle nennenswerten Änderungen werden in dieser Datei dokumentiert.

Das Format basiert auf [Keep a Changelog](https://keepachangelog.com/de/1.0.0/).
Dieses Projekt verwendet [Semantic Versioning](https://semver.org/lang/de/).
Einträge ab Version 1.0.0 werden von python-semantic-release aus den
Conventional Commits generiert.

<!-- version list -->

## v1.6.1 (2026-12-16)

### Bug Fixes

- Verwaltungs-Views verlangen serverseitig is_staff (KK-11)
  ([#83](https://github.com/mabaumga/karteikarten/pull/83),
  [`9e5a07b`](https://github.com/mabaumga/karteikarten/commit/9e5a07b990ce8e44e3c4778dece51c31acb5c981))

- **app-info**: Borg_config auf karteikarten umstellen (KK-9)
  ([#81](https://github.com/mabaumga/karteikarten/pull/81),
  [`0d4e158`](https://github.com/mabaumga/karteikarten/commit/0d4e15836f9e282157b2738c455470ebd4223eef))

### Chores

- Gate und venv auf Python 3.15 (KK-13) ([#79](https://github.com/mabaumga/karteikarten/pull/79),
  [`408f3c6`](https://github.com/mabaumga/karteikarten/commit/408f3c6a5c9be690704385bc38befd673763359b))

- **app-info**: Landschaft setzen (INFRA-257)
  ([#80](https://github.com/mabaumga/karteikarten/pull/80),
  [`d99d587`](https://github.com/mabaumga/karteikarten/commit/d99d58759e0405c933edec19315c9d655cf885af))

- **deps**: Ausstehende Minor- und Patch-Updates nachziehen (KK-12)
  ([#84](https://github.com/mabaumga/karteikarten/pull/84),
  [`175fe33`](https://github.com/mabaumga/karteikarten/commit/175fe33bd3d53b55a069835623207ab4946a1bbe))

### Refactoring

- Quellwurzel src/ einführen (KK-3) ([#82](https://github.com/mabaumga/karteikarten/pull/82),
  [`bbe09b8`](https://github.com/mabaumga/karteikarten/commit/bbe09b845c306e342999ab451c7d11d744692028))


## v1.6.0 (2026-12-14)

### Bug Fixes

- .venv ohne Schraegstrich ignorieren — sonst rutscht ein Symlink durch
  ([#67](https://github.com/mabaumga/karteikarten/pull/67),
  [`972262e`](https://github.com/mabaumga/karteikarten/commit/972262e1babe561f9e39bc1627df401709b25220))

- STORAGES statt STATICFILES_STORAGE — die Einstellung war unter Django 6 tot
  ([#66](https://github.com/mabaumga/karteikarten/pull/66),
  [`a2d9104`](https://github.com/mabaumga/karteikarten/commit/a2d91047326750c03b9c69cfa28cc4dd335fecbc))

- **ci**: Action-Bumps aus dem Auto-Merge nehmen, sie sind nicht mergebar (IN-7)
  ([#54](https://github.com/mabaumga/karteikarten/pull/54),
  [`076bbad`](https://github.com/mabaumga/karteikarten/commit/076bbade95c96db833ac8f10016561e59f4454f3))

- **ci**: Auto-Merge ohne Luecke — eine Entscheidung, zwei Ausgaenge (IN-7)
  ([#55](https://github.com/mabaumga/karteikarten/pull/55),
  [`65146fc`](https://github.com/mabaumga/karteikarten/commit/65146fc1462411c26209e48c149593ab4d72a1ab))

- **imports**: Doppelten Count-Import nach dem Merge aufloesen
  ([#34](https://github.com/mabaumga/karteikarten/pull/34),
  [`3e307bf`](https://github.com/mabaumga/karteikarten/commit/3e307bf52e44c0e7c4b445d5533b65705c6ce6c6))

- **vokabeln**: Vokipedia-Artefakte aus A plus! Band 4 raeumen
  ([#35](https://github.com/mabaumga/karteikarten/pull/35),
  [`065dfe2`](https://github.com/mabaumga/karteikarten/commit/065dfe22824bef072c17377f8ad0d7890d17259d))

### Build System

- GitPython-Obergrenze entfaellt — von beiden Seiten behoben
  ([#65](https://github.com/mabaumga/karteikarten/pull/65),
  [`8059696`](https://github.com/mabaumga/karteikarten/commit/8059696e544d3b7e9d7c40ca69e467aae35623f2))

- **release**: Lokaler Release-Weg fuer ship.sh, Deploy nach Unraid (KK-10)
  ([#77](https://github.com/mabaumga/karteikarten/pull/77),
  [`e241e1e`](https://github.com/mabaumga/karteikarten/commit/e241e1e647b3eced4c61e7a046d1123e9896a244))

### Chores

- Plattenplatz raus aus dem Health-Payload ([#60](https://github.com/mabaumga/karteikarten/pull/60),
  [`0b06f8b`](https://github.com/mabaumga/karteikarten/commit/0b06f8b9d0f7ec96e0a4d532501d33fc2dc2ca4e))

- Ruff auf 0.16.8 angleichen (INFRA-211) ([#68](https://github.com/mabaumga/karteikarten/pull/68),
  [`27092f7`](https://github.com/mabaumga/karteikarten/commit/27092f7b61e2d2e44e82c07d08641ec7516dcee8))

- **dependabot**: GitPython von Updates ausnehmen
  ([#51](https://github.com/mabaumga/karteikarten/pull/51),
  [`d5afa9b`](https://github.com/mabaumga/karteikarten/commit/d5afa9bbf6db154c8b129c2ac3466278528c8fca))

- **deploy**: Karteikarten laeuft jetzt auf Unraid (INFRA-302)
  ([#74](https://github.com/mabaumga/karteikarten/pull/74),
  [`9abaaf9`](https://github.com/mabaumga/karteikarten/commit/9abaaf9d08bd89ce9dd7fb5cfb292df3a3a8ecd3))

- **deps**: Bump dependabot/fetch-metadata from 2 to 3
  ([#57](https://github.com/mabaumga/karteikarten/pull/57),
  [`3e977b8`](https://github.com/mabaumga/karteikarten/commit/3e977b8d1d14008ed7d4c9efd0ba2ca6f3d11d7c))

- **deps**: Bump django from 6.1.2 to 6.1.4
  ([#78](https://github.com/mabaumga/karteikarten/pull/78),
  [`9e44ec7`](https://github.com/mabaumga/karteikarten/commit/9e44ec7657a1087f28374c8a90375002fe2f0d22))

- **deps**: Bump python from 3.14-slim to 3.15-slim
  ([#72](https://github.com/mabaumga/karteikarten/pull/72),
  [`83ab80a`](https://github.com/mabaumga/karteikarten/commit/83ab80abc3e308741fc96db263fa9049c255045c))

- **deps**: Bump the python-deps-minor-patch group across 1 directory with 4 updates
  ([#53](https://github.com/mabaumga/karteikarten/pull/53),
  [`72a09b3`](https://github.com/mabaumga/karteikarten/commit/72a09b3f92ade164706ea9c6c588cb3ea99b7b7b))

- **deps**: Bump the python-deps-minor-patch group with 2 updates
  ([#69](https://github.com/mabaumga/karteikarten/pull/69),
  [`f415a3e`](https://github.com/mabaumga/karteikarten/commit/f415a3ed35924b7f0d2313abd26a9f8cec757034))

- **deps**: Bump the python-deps-minor-patch group with 5 updates
  ([#73](https://github.com/mabaumga/karteikarten/pull/73),
  [`6f900a5`](https://github.com/mabaumga/karteikarten/commit/6f900a50e6d9b8c2b4f9acef3027a56482555876))

- **deps**: Dependabot-Versions-Updates monatlich statt woechentlich
  ([#62](https://github.com/mabaumga/karteikarten/pull/62),
  [`7493886`](https://github.com/mabaumga/karteikarten/commit/74938860bf11b0dd238b0978fbc0437ae7470ad2))

- **deps-dev**: Bump ruff in the python-deps-minor-patch group
  ([#58](https://github.com/mabaumga/karteikarten/pull/58),
  [`d6aea70`](https://github.com/mabaumga/karteikarten/commit/d6aea7019217bfc461ffa4604714ac19ef983f18))

- **docker**: Testcode aus dem Produktions-Image ausschliessen (INFRA-336)
  ([#71](https://github.com/mabaumga/karteikarten/pull/71),
  [`a5a03ac`](https://github.com/mabaumga/karteikarten/commit/a5a03accc715c088489a6bd1c7c86a932d476a41))

- **typen**: Pyright im Modus standard ins Gate (SK-21)
  ([#70](https://github.com/mabaumga/karteikarten/pull/70),
  [`44fa7ba`](https://github.com/mabaumga/karteikarten/commit/44fa7babb4f32129122c304c8bee63f01823f403))

- **vokabeln**: Camden Town 10 als Import-Datei
  ([#33](https://github.com/mabaumga/karteikarten/pull/33),
  [`6331ff7`](https://github.com/mabaumga/karteikarten/commit/6331ff7f80f2e7dfb89c1aa9479d63126c8e3f64))

- **werkzeuge**: Ruff-Hook nimmt das venv statt eigener rev (INFRA-415)
  ([#76](https://github.com/mabaumga/karteikarten/pull/76),
  [`74e5548`](https://github.com/mabaumga/karteikarten/commit/74e5548d7c6b5e4cffcd0512d4903f09a9a00662))

### Continuous Integration

- Secret-Scan (gitleaks) einrichten ([#59](https://github.com/mabaumga/karteikarten/pull/59),
  [`e4d5a7e`](https://github.com/mabaumga/karteikarten/commit/e4d5a7ee12e543eb0ef3abc96ff20e76191ccea7))

### Documentation

- Login-Modell in FACHLICHE_BESCHREIBUNG, Release-Weg in STACK/AGENTS (KK-10)
  ([#77](https://github.com/mabaumga/karteikarten/pull/77),
  [`e241e1e`](https://github.com/mabaumga/karteikarten/commit/e241e1e647b3eced4c61e7a046d1123e9896a244))

- **agents**: AGENTS.md als einzige Regelquelle, CLAUDE.md nur @AGENTS.md (SK-23)
  ([#75](https://github.com/mabaumga/karteikarten/pull/75),
  [`36d2d00`](https://github.com/mabaumga/karteikarten/commit/36d2d00ff4997dee3173b0e52f82707058c117ee))

- **deps**: "Kein Auto-Merge" stimmt nicht mehr
  ([#56](https://github.com/mabaumga/karteikarten/pull/56),
  [`dc7a5cb`](https://github.com/mabaumga/karteikarten/commit/dc7a5cbd4114554bc6ed8ae4fd3bc1a0e7c1c400))

### Features

- **ci**: Gitleaks-Regel fuer htpasswd-Eintraege
  ([#63](https://github.com/mabaumga/karteikarten/pull/63),
  [`8d4b185`](https://github.com/mabaumga/karteikarten/commit/8d4b1850b0a93e6bb0e5de1177cbd26f158b46eb))

- **gate**: Format-check und migrations-check ins Gate aufnehmen
  ([#52](https://github.com/mabaumga/karteikarten/pull/52),
  [`b48f242`](https://github.com/mabaumga/karteikarten/commit/b48f242fa5bf80397b83248825cd551a2b0ad45a))

- **offline**: Einzelne Lernbloecke aufs Geraet laden
  ([#34](https://github.com/mabaumga/karteikarten/pull/34),
  [`3e307bf`](https://github.com/mabaumga/karteikarten/commit/3e307bf52e44c0e7c4b445d5533b65705c6ce6c6))

### Performance Improvements

- **ci**: Gitleaks als Schritt statt als eigener Job
  ([#61](https://github.com/mabaumga/karteikarten/pull/61),
  [`acc2569`](https://github.com/mabaumga/karteikarten/commit/acc25699d7356bcfc84df3990af624ec9dffa3c8))

- **ci**: Nur ein Lauf je Zweig (concurrency)
  ([#64](https://github.com/mabaumga/karteikarten/pull/64),
  [`cc2ca8f`](https://github.com/mabaumga/karteikarten/commit/cc2ca8f3ccf2b20dcd0645dab2c1903f073597cc))


## v1.5.0 (2026-08-28)

### Features

- **struktur**: Buecher und Kapitel pflegen, Blockauswahl als Baum
  ([#47](https://github.com/mabaumga/karteikarten/pull/47),
  [`e7cf600`](https://github.com/mabaumga/karteikarten/commit/e7cf600db95db1b5ba26e10973e13fbb5c7203fd))

- **tests**: Frei zusammengestellte Uebungssets ueber Block- und Buchgrenzen
  ([#48](https://github.com/mabaumga/karteikarten/pull/48),
  [`aed7565`](https://github.com/mabaumga/karteikarten/commit/aed75658130a7bac3833d7c08e5a5c7aa3195649))


## v1.4.0 (2026-08-28)

### Features

- **fortschritt**: Nach Schulfach und Lehrbuch gliedern, Blockstand in der Abfrage
  ([#46](https://github.com/mabaumga/karteikarten/pull/46),
  [`f6f5fd8`](https://github.com/mabaumga/karteikarten/commit/f6f5fd80779c50f358cab780b77fc264f7137cc3))


## v1.3.0 (2026-08-28)

### Bug Fixes

- **lernen**: Karten zufaellig statt in fester Reihenfolge abfragen
  ([#42](https://github.com/mabaumga/karteikarten/pull/42),
  [`30c4089`](https://github.com/mabaumga/karteikarten/commit/30c40899b13f035e2049b238f1d8552040d82df0))

- **release**: Semantic-release wieder lauffaehig machen
  ([#40](https://github.com/mabaumga/karteikarten/pull/40),
  [`c2c7fc8`](https://github.com/mabaumga/karteikarten/commit/c2c7fc8ad45201e4d47478d17c910ccf29c6dc9d))

- **release**: Semantic-release wieder lauffähig machen
  ([#40](https://github.com/mabaumga/karteikarten/pull/40),
  [`c2c7fc8`](https://github.com/mabaumga/karteikarten/commit/c2c7fc8ad45201e4d47478d17c910ccf29c6dc9d))

### Documentation

- Unraid-Altinstanz aus der Doku entfernen ([#41](https://github.com/mabaumga/karteikarten/pull/41),
  [`d5f0e63`](https://github.com/mabaumga/karteikarten/commit/d5f0e63794b5c41f65cb0ebc0ecb19e838cdb548))

- **makefile**: Deploy-Hinweis zeigt auf Hetzner statt Unraid
  ([#40](https://github.com/mabaumga/karteikarten/pull/40),
  [`c2c7fc8`](https://github.com/mabaumga/karteikarten/commit/c2c7fc8ad45201e4d47478d17c910ccf29c6dc9d))

### Features

- **lernen**: Tippmodus — die Antwort wird eingetippt statt aufgedeckt
  ([#45](https://github.com/mabaumga/karteikarten/pull/45),
  [`909e532`](https://github.com/mabaumga/karteikarten/commit/909e532ef96409310090ec0c83ea10ac52d5ce17))

- **ui**: Neustrukturierung — vier Bereiche, ein Weg ins Lernen, Fortschritt
  ([#44](https://github.com/mabaumga/karteikarten/pull/44),
  [`40c0915`](https://github.com/mabaumga/karteikarten/commit/40c09154bdd88d659f5087ffc8125f0f1e23f90d))


## v1.2.0 (2026-08-28)

### Bug Fixes

- **deps**: Dependabot-Gruppierung nach update-type
  ([`2c81280`](https://github.com/mabaumga/karteikarten/commit/2c81280409318d6fd73483502113db530d2690ac))

- **lint**: 16 Lint-Befunde bereinigt, ruff check ins Quality-Gate
  ([#9](https://github.com/mabaumga/karteikarten/pull/9),
  [`3885f63`](https://github.com/mabaumga/karteikarten/commit/3885f63d981555b735910fc9e46ab98ae93c97e3))

- **lint**: Ruff-Regelsatz explizit festschreiben + ruff/pytest aktualisieren
  ([`1348f49`](https://github.com/mabaumga/karteikarten/commit/1348f497027d6cebe9e23aad763d9d943f201e91))

### Chores

- **app-info**: Typ + lifecycle gem. Standards-Review 2026-08
  ([`2b1b412`](https://github.com/mabaumga/karteikarten/commit/2b1b4120b86bb730d1725581a7ee9ee3a4ec7713))

- **deps**: Bump actions/checkout from 4 to 7
  ([`0d32867`](https://github.com/mabaumga/karteikarten/commit/0d32867642f91a54903808d071ae20ec56800809))

- **deps**: Bump actions/setup-python from 5 to 7
  ([`fc31902`](https://github.com/mabaumga/karteikarten/commit/fc31902a528ca8e2b54e7182eec2c965d98106ca))

- **deps**: Bump docker/build-push-action from 6 to 7
  ([`5ea4cfd`](https://github.com/mabaumga/karteikarten/commit/5ea4cfd8bbf0d51d01fcb118c1093a6dcb92d23b))

- **deps**: Bump docker/login-action from 3 to 4
  ([`0abd3cc`](https://github.com/mabaumga/karteikarten/commit/0abd3cc4ce7f72d8f7595e53078f4a626f1c90c5))

- **deps**: Bump python from 3.12-slim to 3.14-slim
  ([`c3d3968`](https://github.com/mabaumga/karteikarten/commit/c3d3968a3e9aea3d9049a3c9aa3aba158c012298))

- **deps**: Bump sqlparse from 0.5.5 to 0.6.0
  ([#25](https://github.com/mabaumga/karteikarten/pull/25),
  [`34e4269`](https://github.com/mabaumga/karteikarten/commit/34e42692b1a69f1be67272b3f393fe5cb349ba5b))

- **deps**: Bump the python-deps-minor-patch group across 1 directory with 2 updates
  ([#29](https://github.com/mabaumga/karteikarten/pull/29),
  [`fadd3ef`](https://github.com/mabaumga/karteikarten/commit/fadd3ef062f6c4e61a61c6eaaba8f406a1bd8640))

- **deps**: Bump the python-deps-minor-patch group across 1 directory with 2 updates
  ([`e5bf0fc`](https://github.com/mabaumga/karteikarten/commit/e5bf0fc8a72a69603ee5a3a6a0070c47c0a9f627))

- **deps**: Bump the python-deps-minor-patch group across 1 directory with 5 updates
  ([#26](https://github.com/mabaumga/karteikarten/pull/26),
  [`3a5c917`](https://github.com/mabaumga/karteikarten/commit/3a5c9178db55c792a35738464c6dd0666de7fe95))

- **deps**: Dependabot statt dependency-check-Eigenbau (Standards-Review 2026-08 §9)
  ([`1365ec5`](https://github.com/mabaumga/karteikarten/commit/1365ec532d2b5cedc1cd021989d9f3667c2601f7))

- **gate**: Ruff flottenweit auf 0.16.4 konsolidieren
  ([#30](https://github.com/mabaumga/karteikarten/pull/30),
  [`b1260b6`](https://github.com/mabaumga/karteikarten/commit/b1260b67d720438c72d06949ad8200654d57487b))

- **hooks**: Pre-commit-hooks auf v6.0.0 ([#31](https://github.com/mabaumga/karteikarten/pull/31),
  [`3b5b498`](https://github.com/mabaumga/karteikarten/commit/3b5b498a6c9e12dc8d009111e7290d0ffeac452d))

- **qualitaet**: Pruefung beim Commit und beim Push
  ([#28](https://github.com/mabaumga/karteikarten/pull/28),
  [`09ab4fe`](https://github.com/mabaumga/karteikarten/commit/09ab4feebfcc1a3edd4fe025bcc5c8f4d5371f4b))

- **security**: Gitleaks als Pre-Commit-Hook, .env-Varianten gesperrt
  ([#32](https://github.com/mabaumga/karteikarten/pull/32),
  [`be9e0bb`](https://github.com/mabaumga/karteikarten/commit/be9e0bbaf89a3286ae158208ae75ba6db886d588))

### Code Style

- Repo mit ruff formatieren + Format-Pruefung ins Gate
  ([#10](https://github.com/mabaumga/karteikarten/pull/10),
  [`0faadf9`](https://github.com/mabaumga/karteikarten/commit/0faadf928c4b8db6591f52f15d13ef4edee24cc8))

### Documentation

- README ergaenzen ([#36](https://github.com/mabaumga/karteikarten/pull/36),
  [`9273880`](https://github.com/mabaumga/karteikarten/commit/92738806aea028d146053a95d1576b380b20d13f))

- **changelog**: Einfuegemarke fuer semantic-release ergaenzen
  ([#39](https://github.com/mabaumga/karteikarten/pull/39),
  [`c08e3f4`](https://github.com/mabaumga/karteikarten/commit/c08e3f49b0ded0dfe652ef72f26ebebb5c71868a))

### Features

- **dashboard**: Lernbloecke nach Schulfach filtern
  ([#38](https://github.com/mabaumga/karteikarten/pull/38),
  [`613f22c`](https://github.com/mabaumga/karteikarten/commit/613f22c0cd56b74c3b4a58b0f273f29759f8f037))

- **lernen**: Karten fuer eine Lernsitzung abwaehlen
  ([#37](https://github.com/mabaumga/karteikarten/pull/37),
  [`2a11857`](https://github.com/mabaumga/karteikarten/commit/2a118575da06b4eb8489610c3e94872900bb4692))

- **release**: Release-dry-run ergaenzt ([#8](https://github.com/mabaumga/karteikarten/pull/8),
  [`f3aa901`](https://github.com/mabaumga/karteikarten/commit/f3aa901ae38406f04bf8f8f31b2be68f5d0ae887))

- **tests**: Testinfrastruktur + erste Tests fuer den Health-Report
  ([#9](https://github.com/mabaumga/karteikarten/pull/9),
  [`3885f63`](https://github.com/mabaumga/karteikarten/commit/3885f63d981555b735910fc9e46ab98ae93c97e3))

- **tests**: Testinfrastruktur, erste Tests und Lint-Bereinigung
  ([#9](https://github.com/mabaumga/karteikarten/pull/9),
  [`3885f63`](https://github.com/mabaumga/karteikarten/commit/3885f63d981555b735910fc9e46ab98ae93c97e3))


## [Unreleased]

### Added
- Versionsanzeige im Footer (`__version__` als Single Source)
- Health-Endpoint `GET /health/` (Datenbank- und Speicher-Check) für Docker + Uptime Kuma
- Make-Targets `init`, `check`, `release`, `deploy`
- AGENTS.md (KI-Steckbrief) und app-info.yml (Skill-Provenienz)
- Release-Pipeline mit python-semantic-release (Version + CHANGELOG + Tag + Docker-Push nach ghcr.io)

### Changed
- Container-Registry vereinheitlicht auf `ghcr.io/mabaumga`

## [1.0.0] - 2026-06-04

### Added
- Erste stabile Baseline der produktiv auf Unraid laufenden Karteikarten-App
