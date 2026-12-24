# Stand der Rust-Fassung

Zweig `feat/rust`, kein Merge nach `main` vor dem Umschalten (`bauplan.md`). Gemessen: `messwerte.md`.

| Welle | Stand | Was grün ist |
|---|---|---|
| W0 Gerüst | grün (24.12.2026) | Workspace, Toolchain 1.100.1, Lints, `deny.toml` mit `allow-git`, `arch.sh`, Make-Ziele `rust-*`, pre-commit/pre-push |
| W1 Domäne (KK-32) | 1a bis 1e grün, 1f offen | Begriffe und Ids, Leitner, Antwortprüfung, Lernmodi, Abfrage, Kartenauswahl, kombiniertes Lernen, Übungssets, Statistik, Startseite, Blockauswahl, Profil; 89 Domänen-Szenarien, Vertragsfälle für alle Port-Methoden gegen den Speicher |

## Offen in Welle 1

- **1f JSON-Import:** nach KK-40 (Abgleich per Schlüssel, Lernstand bleibt) statt 1:1; gehört mit dem
  Upload in die Import-Welle (`widersprueche.md` Nr. 13).
- Pflege von Lernstoff und Konten (Verwaltung) hat noch keine Ports; der Speicher legt an, was die
  Szenarien brauchen („Vorbereiten“). Die Ports kommen mit Welle 5.
- Sitzungszustand der Abfrage (`Lernsitzung`: Kartenauswahl, letzte Karte, Leiste) hält ab Welle 3
  der Web-Adapter in `rs_sitzung`.

## Aufbau

- `domain/`: `id`, `lernstoff`, `leitner`, `antwortpruefung`, `lernmodus`, `abfrage`, `statistik`,
  `ports` (Lernstoff, Lernstand, Konten, Uebungssets, zusammen `Bestaende`; `Umwelt` für Uhr und
  Zufall), `anwendung/` mit `fassade.rs` als einzigem Weg des Web-Adapters.
- `adapter/db-memory`, `adapter/umwelt-test`: Attrappen, nur hinter Feature `demo`.
- `tests/szenarien/domaene.rs` (cucumber, `features/domaene/`), `vertraege.rs` (`faelle!` je Adapter).
