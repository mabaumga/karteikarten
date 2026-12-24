# Widersprüche und Befunde beim Neubau (Liste, Django gilt)

Gesammelt beim Schreiben der Domäne (Welle 1, KK-32), nicht still entschieden. Die älteren
Widersprüche Doku gegen Code stehen in `docs/http-szenarien.md` (Abschnitt „Widersprüche“).
Spalte „Rust“: was die Rust-Fassung heute tut. Offene Fragen an Marc sind markiert.

| Nr. | Befund | Django | Rust | Stand |
|---|---|---|---|---|
| 1 | Schulfach-Filter uneinheitlich: Startseite `/?fach=` filtert nach dem **angezeigten** Schulfach (Lehrwerk der Einheit vor dem direkten Feld), Blockauswahl `/meine-lernbloecke/?fach=` nach dem **direkten** Feld `Lernblock.schulfach_id` | so | 1:1 (`startseite`, `blockauswahl`) | Kandidat für `verbesserungen.md` |
| 2 | `/meine-lernbloecke/?fach=abc` bzw. `?stufe=abc`: Django filtert ungeprüft mit dem Text (`schulfach_id=fach_id`) | vermutlich 500 (`ValueError`), nicht gemessen | Text, der keine Nummer ist, wirkt als kein Filter (die Auswahl zeigt den Text trotzdem als gewählt an, wie Django) | W5: kein Szenario; nicht gemessen, Kandidat für `verbesserungen.md` |
| 3 | `/meine-lernbloecke/speichern/` mit der Nummer eines Blocks, den es nicht gibt | `bulk_create` verletzt den Fremdschlüssel, vermutlich 500 | Port übergeht unbekannte Blöcke | **Marc 24.12.2026: übergehen** (`verbesserungen.md` Nr. 6) |
| 4 | Tipp-Antwort `richtung=rueckwaerts` an einer Karte aus einem einseitigen Block | Lösung ist trotzdem der Begriff | 1:1 (`tipp_antwort`) | hingenommen |
| 5 | Lesende Seiten schreiben: Startseite, Blockseite, Kartenauswahl, Testliste und Testseite legen für jede Karte einen Lernstand an (`get_or_create_for_user`) | so | 1:1 (Port `kartenstaende_sichern`) | Kandidat für `verbesserungen.md` |
| 6 | Fällige Karten eines Tests zählt Django über die Abfrage mit `limit=999` | höchstens 999 | 1:1 | hingenommen |
| 7 | Problemkarten bei gleicher Fehlerzahl: Reihenfolge hängt an `GROUP BY karte_id` in SQLite | kleinere Nummer zuerst (gemessen nicht, SQLite-Verhalten) | kleinere Kartennummer zuerst; die Reihenfolge rechnet die Domain aus den Antworten, der Adapter liefert sie nur nach Zeitstempel und Nummer | erledigt (W2): kein Adapter-Vertrag nötig |
| 8 | Totes Django-Gut: `Karteikarte.fach`, `Karteikarte.naechste_wiederholung`, `Karteikarte.richtig_beantwortet/falsch_beantwortet`, `Lernblock.faellige_karten`, `karten_pro_fach`, `GlobaleStatistik` werden von keiner Ansicht benutzt (gilt nur `BenutzerKarteStatus`) | vorhanden, unbenutzt | nicht abgebildet | DoR 16; Spalten bleiben im Schema (Django besitzt es) |
| 9 | `Lernergebnis.benutzer` ist nullbar (Altbestand ohne Konto) | Zeilen ohne Konto zählen nirgends | Port liefert nur Zeilen des Kontos | erledigt (W2, `db-sqlite/tests/django_formate.rs`) |
| 10 | `round()` in Python rundet ,5 zur geraden Zahl (12,5 → 12) | so | `round_ties_even`, Unit-Test | 1:1 |
| 11 | `\w` in der Antwortprüfung: Python „alphanumerisch oder `_`“, Rust `char::is_alphanumeric` | — | gleich für alle geprüften Fälle (24 Fälle gegen Python 3.15 abgeglichen); Abweichung nur bei exotischen Zeichen möglich | hingenommen |
| 12 | „Heute“ ist der Tag in `Europe/Berlin` (`TIME_ZONE`, `date.today()`), Antworten des Tages zählen über `zeitstempel__date` in derselben Zone | so | Port `Umwelt::heute`/`tagesgrenzen`; Test-Umwelt fest UTC+1, echte Umwelt `umwelt-system` mit den Regeln von Europe/Berlin (`jiff`) | erledigt (W3, Unit-Tests Sommer, Winter, Umstellungstage) |
| 13 | JSON-Import (Etappe 1f): Bauplan sagt „Ersetzen samt Lernstand 1:1“, Marc hat mit KK-40 beschlossen: Abgleich per Schlüssel, Lernstand bleibt | Ersetzen, Lernstand weg | noch nicht gebaut | gehört in die Import-Welle; Bauplan dort anpassen |
| 14 | Sitzungs-Cookie: ADR 0002 nennt „eigenen Namen“, die Szenarien setzen `sessionid` | `sessionid` | `sessionid` (Entscheidung E5) | hingenommen, ADR-Wortlaut bei Gelegenheit anpassen |
| 15 | `/health/` meldet die Versionsnummer; das Szenario verlangt `1.` | 1.x | 0.1.0 bis zum Umschalten, dann 2.0.0 | Szenario geteilt, Versionsteil `@nur_django` |
| 16 | `/login` ohne Schrägstrich | 301 auf `/login/` (`APPEND_SLASH`) | 404 | erledigt (W5): 301 wie `APPEND_SLASH`, `widersprueche.feature` grün |
| 17 | `api/sync/push/` mit `richtig` oder `modus` in einer Form, die kein Formularwert ist (`"richtig": "ja"`, `"modus": null`) | `richtig` zählt nach Pythons Wahrheitswert für den Stand, das Speichern des Lernergebnisses scheitert dann (`BooleanField` lehnt `"ja"` ab, `modus` `NULL` verletzt `NOT NULL`): 500, Stand schon geändert (keine Transaktion) | `richtig` nach Pythons Wahrheitswert, gespeichert als 0/1; `modus` `null` gilt als „klassisch“, andere Werte als Text; die Buchung in einer Transaktion, 200 | hingenommen (W4); die eigene PWA sendet nur `true`/`false` und Text |
| 18 | Reihenfolge der Liste `status` in `api/sync/pull/` | ohne `ordering` (praktisch Anlage-Reihenfolge) | nach Kartennummer | hingenommen; die PWA legt die Stände nach Karte ab, die Reihenfolge zählt nicht |
| 19 | `api/sync/push/` mit `karte_id` als Text, Kommazahl oder Wahrheitswert | Pythons `int()`: `"7"` und `7.9` treffen Karte 7, `true` Karte 1, `"abc"` ist 400 | gleich (`python_int` im Web-Adapter, Unit-Test) | 1:1 |
| 20 | PWA-Symbol im Manifest | `data:`-SVG mit Emoji 📚 (Darstellung je Gerät verschieden, maskierbar ohne Rand) | eigene Dateien `/static/symbole/` (SVG, PNG 192 und 512, Motiv im sicheren Bereich) | bewusst (W4); Marc sieht das neue Symbol erst nach dem Umschalten |
| 17 | Kartenliste der Verwaltung zeigt `Karteikarte.fach` (altes globales Feld), AGENTS.md verbietet das | globales Feld | persönliche Stufe des Mitarbeiters (fehlt der Stand: 1); harte Regel geht vor | W5, kein Szenario prüft die Zahl |
| 18 | Multiple Choice: Buchstaben rendern als „0A“, „1B“ … (`add:-1\|make_list\|first` + `cycle`) | „0A“ … | 1:1 in Block und Test | Kandidat `verbesserungen.md` Nr. 8 |
| 19 | `lernen_tippen.html` erbt von `base.html` und überschreibt den nicht vorhandenen Block `nav_right`: Navigation sichtbar, kein Abbrechen, keine Leiste | so | 1:1 | Kandidat `verbesserungen.md` Nr. 9 |
| 20 | `confirm()`/`alert()` in Vorlagen und JS | Browser-Dialog | Bootstrap-Dialog `#bestaetigung` (`data-bestaetigen`), Hinweise als Element in der Seite | UI-Wächter verlangt es (CSP-Entscheidung), W5 |
| 21 | Benutzerliste und -formular legen in Django die Statistik-Zeile an (`get_or_create`) | angelegt | nicht angelegt, fehlende Zeile gilt als Vorgabe | W5 5e, hingenommen |
| 22 | Uhrzeit in Sicherungsnamen und „Erstellt“: lokale Wanduhr | Europe/Berlin | Zeit seit lokaler Mitternacht; an den zwei Umstellungstagen nach dem Wechsel eine Stunde daneben | W5 5e, hingenommen; Sicherung nicht byteweise gegen den Python-Exporter verglichen (Probe in W6) |
