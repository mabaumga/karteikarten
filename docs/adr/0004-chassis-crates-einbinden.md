# ADR 0004: Chassis-Crates per Git-Tag einbinden, nur notfalls vorübergehend vendoren

- **Status:** Akzeptiert (entschieden 24.12.2026, Marc: ja; vorgeschlagen 23.12.2026)
- **Ticket:** KK-29 (Sammelticket KK-25), betrifft Welle 3 (KK-34)

## Kontext

Die Rust-Fassung braucht `chassis-zugang` (Kennwortprüfung `pbkdf2_sha256`, Login-Sperre),
`chassis-csrf`, `chassis-sitzung` (Token, Cookie, Port `Speicher`) und `chassis-web`
(Sicherheitskopfzeilen samt CSP, `Vary: HX-Request`, Health-Antwort). Nicht nötig: `chassis-oidc`
(keine Portal-Anmeldung), `chassis-fernet` (keine Fremd-Zugangsdaten), `chassis-pdf*`,
`chassis-rechnung*`.

Stand 23.12.2026: Die Crates liegen im Chassis nur auf offenen Zweigen (PR #102
`feat/rust-pdf`, PR #103 `feat/rust-crates-uebernahme`, Workspace-Version 0.1.0, Edition 2024,
`rust-version = "1.100"`). Es gibt **keinen** Tag `rust-v0.1.0`; die Anleitung
`docs/rust-dienste-einbinden.md` gibt es weder auf `main` noch auf den Zweigen. Die vier Crates
kennen weder Dienst noch Datenbank (geprüft an `Cargo.toml` und README); SQLite ist für sie kein
Hindernis.

Nachtrag 24.12.2026: Der Tag `rust-v0.1.0` steht jetzt auf `origin/main` des Chassis, ebenso die
Anleitung `docs/rust-dienste-einbinden.md` (Einbindung nur per HTTPS, Unterverzeichnis nicht angeben,
alle Chassis-Pakete auf denselben Tag, `allow-git` in `deny.toml`, Token beim Image-Bau als
BuildKit-Secret). Damit gilt Punkt 2; der Rückfall B wird nicht gebraucht.

## Alternativen

| | A: Git-Tag (Empfehlung) | B: vorübergehend vendoren | C: Pfad auf eine lokale Arbeitskopie |
|---|---|---|---|
| Einbindung | `chassis-zugang = { git = "https://github.com/mabaumga/chassis", tag = "rust-v0.1.0" }` je Crate in `[workspace.dependencies]` | Kopie nach `rust/vendor/chassis-*` mit Herkunftsvermerk (Commit), `path =` | `path = "../../chassis/rust/crates/…"` |
| Stand | fest, reproduzierbar, `Cargo.lock` hält den Commit | fest, aber Abdrift zum Chassis | wandert mit der Arbeitskopie |
| Image-Bau | braucht Lesezugang zu GitHub beim Bau (Repo privat: `net.git-fetch-with-cli`, Schlüssel nur als Build-Secret, nie im Image) | ohne Netz | im Image nicht baubar |
| Rückbau | entfällt | Kopie löschen, auf A umstellen | entfällt (nur lokal) |
| Vorbild | Python-Chassis der Flotte (Git-Tag) | FinanceHub hat die Crates bis zur Übernahme als Kopie aus SwimManager geführt | – |

## Entscheidung

**A, mit B als Rückfall:**

1. Welle 1 und 2 brauchen kein Chassis; sie beginnen ohne Warten auf den Tag.
2. Steht der Tag `rust-v0.1.0` zu Beginn von Welle 3, wird er wie oben eingebunden; die Anleitung
   `docs/rust-dienste-einbinden.md` des Chassis ist dann maßgeblich und diese Notiz wird angeglichen.
3. Fehlt der Tag dann noch, werden die vier Crates **unverändert** aus dem Commit des PR-Zweigs nach
   `rust/vendor/` kopiert (Herkunft und Commit in `rust/vendor/HERKUNFT.md`). Änderungen daran sind
   verboten; Fehler gehen als Ticket an das Chassis. Mit dem Tag wird die Kopie im selben PR entfernt.
4. C nie im Repo.

## Folgen

- Die Version 0.x des Chassis kann brechen; das Upgrade läuft je Tag in einem eigenen PR.
- Der Bau des Images braucht für A einen Git-Zugang; FinanceHub und SwimManager lösen dasselbe
  (L2-rust-dod, „CI-Zugang zu privaten Abhängigkeiten“ im Skill `app-rahmen`).

## Rückweg

Von A nach B: Crates aus dem getaggten Commit kopieren, `path =` setzen. Von B nach A: Kopie löschen.
Beides berührt die Fachlogik nicht.
