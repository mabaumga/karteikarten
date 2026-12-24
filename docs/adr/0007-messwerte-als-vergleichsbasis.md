# ADR 0007: Messwerte der Django-Fassung sind die Vergleichsbasis der Migration

- **Status:** Akzeptiert (entschieden 24.12.2026, Marc: ja; vorgeschlagen 23.12.2026)
- **Ticket:** KK-31 (Sammelticket KK-25), Audit-Frage 17

## Kontext

Der Skill `rust-migration` verlangt Aufwand, Speicher und Image-Größe vorher und nachher. Ohne
festgehaltene Ausgangswerte lässt sich der Nutzen des Piloten (und damit die Entscheidung für
heilkosten und kurse-ui) nicht belegen.

## Entscheidung

1. Die Ausgangswerte stehen in `rust/docs/messwerte.md` (Codegröße, Gate-Zeit, Image, Speicher), mit
   Stand, Commit, Rechner und dem genauen Verfahren, damit sie wiederholbar sind.
2. Gemessen wird **lokal mit synthetischen bzw. leeren Daten**, nie an der Produktion. Speicher im
   Betrieb ist kein Teil dieser Werte.
3. Die Rust-Fassung wird nach Welle 6 mit **demselben** Verfahren gemessen und in dieselbe Datei
   geschrieben (Spalte Rust), wie in FinanceHub `rust/docs/messwerte.md`.
4. Aufwand je Welle (Agentenzeit) wird am jeweiligen Ticket vermerkt.

## Rückweg

Entfällt (nur Messung).
