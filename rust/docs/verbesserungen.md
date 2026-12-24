# Verbesserungen für nach dem Umschalten (Liste)

Der Neubau bildet die Django-Fassung 1:1 ab. Was beim Bauen besser ginge, steht hier und wird erst
nach dem Umschalten umgesetzt (Skill `rust-migration`). Ausnahme: von Marc beschlossene Punkte.

| Nr. | Vorschlag | Herkunft | Stand |
|---|---|---|---|
| 1 | Lernende auf Verwaltungsrouten mit 403 statt 302 auf `/` | Entscheidung 2 vom 24.12.2026 | nach dem Umschalten |
| 2 | JSON-Import gleicht Karten per Schlüssel ab, der Lernstand bleibt | KK-40, **von Marc beschlossen** | in der Import-Welle bauen (nicht 1:1) |
| 3 | Ein Schulfach-Filter für Startseite und Blockauswahl (angezeigtes Schulfach) | `widersprueche.md` Nr. 1 | offen |
| 4 | Lesende Seiten legen keinen Lernstand an; fehlender Stand gilt als Stufe 1, heute fällig | `widersprueche.md` Nr. 5 | offen |
| 5 | Fällige Karten eines Tests ohne Grenze 999 zählen | `widersprueche.md` Nr. 6 | offen |
| 6 | Unbekannte Blocknummer beim Speichern der Blockauswahl wird übersprungen statt 500 | `widersprueche.md` Nr. 3, **von Marc beschlossen** (24.12.2026) | in W5 gebaut |
| 7 | Meldungen mit dem Tag `error` erscheinen als `alert-error` (kein Bootstrap-Stil); besser `alert-danger` | W5, `messages` 1:1 | nach dem Umschalten |
| 8 | Multiple-Choice-Buchstaben „A“ bis „D“ statt „0A“ … „3D“ | `widersprueche.md` Nr. 18 | nach dem Umschalten |
| 9 | Tipp-Abfrage im Rahmen der Lernansicht (ohne Navigation, mit Abbrechen und Leiste) | `widersprueche.md` Nr. 19 | nach dem Umschalten |
