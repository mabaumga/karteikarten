# language: de
Funktionalität: Tests (frei zusammengestellte Übungssets)
  Ein Test gehört genau einem Konto. Fremde Tests sind unsichtbar: 404, nie 403. Karten werden
  verwiesen, nicht kopiert: eine Antwort im Test stellt dieselbe Stufe weiter wie im Herkunftsblock.
  Auch ein Mitarbeiter sieht nur seine eigenen Tests.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt das Konto "chef" als Mitarbeiter
    Und es gibt den beidseitigen Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
      | Baum    | tree       |
      | Hund    | dog        |
      | Katze   | cat        |
    Und es gibt den Test "Klausur" von "lena" mit den Karten "Haus, Baum"
    Und es gibt den Test "Fremdtest" von "tom" mit den Karten "Hund"
    Und ich bin als "lena" angemeldet

  Szenario: Die Liste zeigt nur die eigenen Tests
    Wenn ich "/tests/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Klausur"
    Und die Antwort enthält den Text "Fremdtest" nicht

  Szenario: Ein neuer Test wird angelegt und geöffnet
    Wenn ich an "/tests/neu/" sende:
      | Feld         | Wert             |
      | name         | Vokabeltest      |
      | beschreibung | Unit 1 bis 3     |
    Dann die Weiterleitung beginnt mit "/tests/"
    Und es gibt 3 Tests
    Und der Test "Vokabeltest" von "lena" hat die Beschreibung "Unit 1 bis 3"

  Szenario: Ein Test ohne Namen wird abgewiesen
    Wenn ich an "/tests/neu/" sende:
      | Feld | Wert |
      | name |      |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "braucht einen Namen"
    Und es gibt 2 Tests

  Szenario: Ein doppelter Name im eigenen Konto wird abgewiesen
    Wenn ich an "/tests/neu/" sende:
      | Feld | Wert    |
      | name | Klausur |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "gibt es schon"
    Und es gibt 2 Tests

  Szenario: Derselbe Name in einem anderen Konto ist erlaubt
    Wenn ich an "/tests/neu/" sende:
      | Feld | Wert      |
      | name | Fremdtest |
    Dann die Weiterleitung beginnt mit "/tests/"
    Und es gibt 3 Tests

  Szenario: Das Detail zeigt die Karten nach Herkunft
    Wenn ich "/tests/{test:Klausur}/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Haus"
    Und die Antwort enthält den Text "Baum"
    Und die Antwort enthält den Text "Hund" nicht

  Szenario: Umbenennen ändert Namen und Beschreibung
    Wenn ich an "/tests/{test:Klausur}/bearbeiten/" sende:
      | Feld         | Wert       |
      | name         | Arbeit     |
      | beschreibung | neu        |
    Dann der Dienst leitet nach "/tests/{test:Klausur}/" weiter
    Und der Test "Arbeit" von "lena" hat die Beschreibung "neu"

  Szenario: Umbenennen auf einen vorhandenen eigenen Namen wird abgewiesen
    Angenommen es gibt den leeren Test "Zweiter" von "lena"
    Wenn ich an "/tests/{test:Klausur}/bearbeiten/" sende:
      | Feld | Wert    |
      | name | Zweiter |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "gibt es schon"

  Szenario: Löschen entfernt den Test, nicht die Karten
    Wenn ich "/tests/{test:Klausur}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/tests/" weiter
    Und es gibt 1 Tests
    Und es gibt 4 Karten

  Szenario: Eine Karte aus dem Test nehmen lässt die Karte bestehen
    Wenn ich "/tests/{test:Klausur}/karte/{karte:Haus}/entfernen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/tests/{test:Klausur}/" weiter
    Und der Test "Klausur" von "lena" enthält 1 Karten
    Und es gibt 4 Karten

  Szenario: Eine nicht vorhandene Karte beim Entfernen ist 404
    Wenn ich "/tests/{test:Klausur}/karte/999999/entfernen/" per POST mit Token aufrufe
    Dann antwortet der Dienst mit Status 404

  Szenario: Das Starten öffnet den bevorzugten Modus
    Wenn ich "/tests/{test:Klausur}/lernen/" abrufe
    Dann der Dienst leitet nach "/tests/{test:Klausur}/lernen/klassisch/" weiter

  Szenario: Die Abfrage des Tests zeigt die Karten des Tests
    Wenn ich "/tests/{test:Klausur}/lernen/klassisch/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "2 &uuml;brig"

  Szenario: Ein unbekannter Modus führt zurück zum Start
    Wenn ich "/tests/{test:Klausur}/lernen/zauber/" abrufe
    Dann der Dienst leitet nach "/tests/{test:Klausur}/lernen/" weiter

  Szenario: Rückwärts geht im Test nur, wenn alle Karten aus beidseitigen Blöcken stammen
    Angenommen es gibt den Lernblock "Einseitig"
    Und der Lernblock "Einseitig" enthält die Karten:
      | Begriff | Definition |
      | eins    | one        |
    Und es gibt den Test "Gemischt" von "lena" mit den Karten "Haus, eins"
    Wenn ich "/tests/{test:Gemischt}/lernen/rueckwaerts/" abrufe
    Dann der Dienst leitet nach "/tests/{test:Gemischt}/lernen/klassisch/" weiter

  Szenario: Rückwärts läuft im Test aus beidseitigen Blöcken
    Wenn ich "/tests/{test:Klausur}/lernen/rueckwaerts/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Multiple Choice braucht im Test mindestens vier Karten
    Wenn ich "/tests/{test:Klausur}/lernen/multiple_choice/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Mindestens 4 Karten"

  Szenario: Eintippen läuft im Test
    Wenn ich "/tests/{test:Klausur}/lernen/tippen/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Eine Antwort im Test stellt die Karte im Herkunftsblock weiter
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert |
      | richtig | true |
    Dann die Karte "Haus" steht für "lena" in Stufe 2
    Und die Karte "Haus" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig

  Szenario: Das Zurücksetzen stellt die Karten des Tests auf heute fällig
    Angenommen die Karte "Haus" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich "/tests/{test:Klausur}/zuruecksetzen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/tests/{test:Klausur}/lernen/" weiter
    Und die Karte "Haus" steht für "lena" in Stufe 4 und ist in 0 Tagen fällig

  Szenario: Der Fortschritt des Tests
    Wenn ich "/tests/{test:Klausur}/fortschritt/" abrufe
    Dann antwortet der Dienst mit Status 200

  # --- Karten aus einem Block übernehmen -------------------------------------------------

  Szenario: Karten werden in einen vorhandenen Test übernommen
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld   | Wert                              |
      | karten | {karte:Hund} \| {karte:Katze}     |
      | test   | {test:Klausur}                    |
    Dann der Dienst leitet nach "/tests/{test:Klausur}/" weiter
    Und der Test "Klausur" von "lena" enthält 4 Karten

  Szenario: Doppelt übernommene Karten bleiben einmal im Test
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld   | Wert               |
      | karten | {karte:Haus}       |
      | test   | {test:Klausur}     |
    Dann der Test "Klausur" von "lena" enthält 2 Karten

  Szenario: Karten werden in einen neuen Test übernommen
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld        | Wert         |
      | karten      | {karte:Hund} |
      | test        | neu          |
      | neuer_name  | Nachschlag   |
    Dann die Weiterleitung beginnt mit "/tests/"
    Und der Test "Nachschlag" von "lena" enthält 1 Karten

  Szenario: Ohne gewählte Karten geht es zurück zur Auswahl
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld | Wert           |
      | test | {test:Klausur} |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/auswahl/" weiter

  Szenario: Ein neuer Test ohne Namen geht zurück zur Auswahl
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld       | Wert         |
      | karten     | {karte:Hund} |
      | test       | neu          |
      | neuer_name |              |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/auswahl/" weiter

  Szenario: Ein fremder Test als Ziel ist 404
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld   | Wert              |
      | karten | {karte:Hund}      |
      | test   | {test:Fremdtest}  |
    Dann antwortet der Dienst mit Status 404
    Und der Test "Fremdtest" von "tom" enthält 1 Karten

  # Befund KK-23: Heute HTTP 500.
  @befund
  Szenario: Ein Ziel, das keine Zahl ist, ist 404
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld   | Wert         |
      | karten | {karte:Hund} |
      | test   | abc          |
    Dann antwortet der Dienst mit Status 404

  # Befund KK-23: Heute HTTP 500.
  @befund
  Szenario: Ein fehlendes Ziel ist 404 oder eine Rückkehr zur Auswahl
    Wenn ich an "/lernblock/{block:Vokabeln}/in-test/" sende:
      | Feld   | Wert         |
      | karten | {karte:Hund} |
    Dann antwortet der Dienst mit Status 404

  # --- Mandantengrenze: fremde Tests ------------------------------------------------------

  Szenariogrundriss: Ein fremder Test ist für ein Konto unsichtbar (404, nie 403)
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status 404

    Beispiele:
      | pfad                                       |
      | /tests/{test:Fremdtest}/                   |
      | /tests/{test:Fremdtest}/bearbeiten/        |
      | /tests/{test:Fremdtest}/lernen/            |
      | /tests/{test:Fremdtest}/lernen/klassisch/  |
      | /tests/{test:Fremdtest}/fortschritt/       |

  Szenariogrundriss: Ein fremder Test lässt sich nicht verändern
    Wenn ich "<pfad>" per POST mit Token aufrufe
    Dann antwortet der Dienst mit Status 404
    Und es gibt 2 Tests
    Und der Test "Fremdtest" von "tom" enthält 1 Karten

    Beispiele:
      | pfad                                                |
      | /tests/{test:Fremdtest}/loeschen/                   |
      | /tests/{test:Fremdtest}/zuruecksetzen/              |
      | /tests/{test:Fremdtest}/karte/{karte:Hund}/entfernen/ |

  Szenario: Auch ein Mitarbeiter sieht fremde Tests nicht
    Angenommen ich bin als Mitarbeiter "chef" angemeldet
    Wenn ich "/tests/{test:Klausur}/" abrufe
    Dann antwortet der Dienst mit Status 404

  Szenario: Ein fremder Test lässt sich nicht umbenennen
    Wenn ich an "/tests/{test:Fremdtest}/bearbeiten/" sende:
      | Feld | Wert   |
      | name | Gekapert |
    Dann antwortet der Dienst mit Status 404
    Und der Test "Fremdtest" von "tom" enthält 1 Karten

  Szenario: Das Anlegen ohne CSRF-Token wird abgewiesen
    Wenn ich ohne CSRF-Token an "/tests/neu/" sende:
      | Feld | Wert  |
      | name | Neuer |
    Dann antwortet der Dienst mit Status 403
    Und es gibt 2 Tests
