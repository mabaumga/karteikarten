# language: de
Funktionalität: Verwaltung von Lernblöcken, Karten und CSV-Import (nur Mitarbeiter)
  Alle Aktionen verlangen ``is_staff``; ein Lernender wird auf die Startseite geschickt (siehe
  ``rollen.feature``). Formulare lesen die Felder per POST, unbrauchbare Eingaben führen zurück ins
  Formular (Status 200), Erfolg ist eine Weiterleitung.

  Grundlage:
    Angenommen es gibt das Konto "chef" als Mitarbeiter
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
      | Baum    | tree       |
    Und ich bin als Mitarbeiter "chef" angemeldet

  # --- Lernblock --------------------------------------------------------------------------

  Szenario: Ein Lernblock wird angelegt und dem Anlegenden zugeordnet
    Wenn ich an "/lernblock/neu/" sende:
      | Feld         | Wert         |
      | name         | Geometrie    |
      | beschreibung | Dreiecke     |
      | bidirektional | on          |
    Dann die Weiterleitung beginnt mit "/lernblock/"
    Und es gibt 2 Lernblöcke
    Und der Lernblock "Geometrie" hat die Beschreibung "Dreiecke" und ist beidseitig
    Und das Konto "chef" hat 1 gewählte Lernblöcke

  Szenario: Ohne Häkchen ist der Lernblock einseitig
    Wenn ich an "/lernblock/neu/" sende:
      | Feld | Wert      |
      | name | Geometrie |
    Dann der Lernblock "Geometrie" hat keine Beschreibung und ist einseitig

  Szenario: Ein Lernblock ohne Namen wird nicht angelegt
    Wenn ich an "/lernblock/neu/" sende:
      | Feld | Wert |
      | name |      |
    Dann antwortet der Dienst mit Status 200
    Und es gibt 1 Lernblöcke

  Szenario: Ein Lernblock wird bearbeitet
    Wenn ich an "/lernblock/{block:Vokabeln}/bearbeiten/" sende:
      | Feld          | Wert        |
      | name          | Wortschatz  |
      | beschreibung  | Unit 1      |
      | bidirektional | on          |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/" weiter
    Und der Lernblock "Wortschatz" hat die Beschreibung "Unit 1" und ist beidseitig

  Szenario: Ein leerer Name beim Bearbeiten behält den alten Namen
    Wenn ich an "/lernblock/{block:Vokabeln}/bearbeiten/" sende:
      | Feld | Wert |
      | name |      |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/" weiter
    Und der Lernblock "Vokabeln" hat keine Beschreibung und ist einseitig

  Szenario: Ein Lernblock wird samt Karten gelöscht
    Wenn ich "/lernblock/{block:Vokabeln}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/" weiter
    Und es gibt 0 Lernblöcke
    Und es gibt 0 Karten

  Szenario: Das Anlegen ohne CSRF-Token wird abgewiesen
    Wenn ich ohne CSRF-Token an "/lernblock/neu/" sende:
      | Feld | Wert      |
      | name | Geometrie |
    Dann antwortet der Dienst mit Status 403
    Und es gibt 1 Lernblöcke

  Szenario: Das Löschen ohne CSRF-Token wird abgewiesen
    Wenn ich "/lernblock/{block:Vokabeln}/loeschen/" per POST aufrufe
    Dann antwortet der Dienst mit Status 403
    Und es gibt 1 Lernblöcke

  # --- Karten -----------------------------------------------------------------------------

  Szenario: Die Kartenliste zeigt alle Karten des Blocks
    Wenn ich "/lernblock/{block:Vokabeln}/karten/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Haus"
    Und die Antwort enthält den Text "Baum"

  Szenario: Die Suche filtert nach Begriff oder Definition
    Wenn ich "/lernblock/{block:Vokabeln}/karten/?suche=tree" abrufe
    Dann die Antwort enthält den Text "Baum"
    Und die Antwort enthält den Text "Haus" nicht

  Szenario: Eine Karte wird angelegt
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/neu/" sende:
      | Feld        | Wert     |
      | begriff     | Hund     |
      | definition  | dog      |
      | beispiele   | Der Hund bellt |
      | zusatz_label | Plural  |
      | zusatz_wert | Hunde    |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/karten/" weiter
    Und es gibt 3 Karten
    Und der Lernblock "Vokabeln" hat in der Datenbank 3 Karten

  Szenario: Mit „weitere“ bleibt das Formular offen
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/neu/" sende:
      | Feld       | Wert |
      | begriff    | Hund |
      | definition | dog  |
      | weitere    | 1    |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/karten/neu/" weiter

  Szenario: Eine Karte ohne Definition wird nicht angelegt
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/neu/" sende:
      | Feld       | Wert |
      | begriff    | Hund |
      | definition |      |
    Dann antwortet der Dienst mit Status 200
    Und es gibt 2 Karten

  # Befund KK-22: Heute HTTP 500.
  @befund
  Szenario: Ein doppelter Begriff im selben Block wird mit einer Meldung abgewiesen
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/neu/" sende:
      | Feld       | Wert  |
      | begriff    | Haus  |
      | definition | home  |
    Dann antwortet der Dienst mit Status 200
    Und es gibt 2 Karten

  Szenario: Eine Karte wird bearbeitet
    Wenn ich an "/karte/{karte:Haus}/bearbeiten/" sende:
      | Feld       | Wert   |
      | begriff    | Gebäude |
      | definition | building |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/karten/" weiter
    Und die Karte "Gebäude" hat die Definition "building"

  Szenario: Leere Felder beim Bearbeiten behalten Begriff und Definition
    Wenn ich an "/karte/{karte:Haus}/bearbeiten/" sende:
      | Feld       | Wert |
      | begriff    |      |
      | definition |      |
    Dann die Karte "Haus" hat die Definition "house"

  # Befund KK-22: Heute HTTP 500.
  @befund
  Szenario: Das Umbenennen auf einen vorhandenen Begriff wird mit einer Meldung abgewiesen
    Wenn ich an "/karte/{karte:Haus}/bearbeiten/" sende:
      | Feld    | Wert |
      | begriff | Baum |
    Dann antwortet der Dienst mit Status 200

  Szenario: Eine Karte wird gelöscht
    Wenn ich "/karte/{karte:Haus}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/karten/" weiter
    Und es gibt 1 Karten

  # --- CSV-Import -------------------------------------------------------------------------

  Szenario: Die Importseite zeigt das Formular
    Wenn ich "/lernblock/{block:Vokabeln}/karten/import/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "csv_file"

  Szenario: Eine CSV-Datei mit Semikolon wird importiert
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/import/" die Datei "karten.csv" hochlade:
      """
      Hund;dog
      Katze;cat;Die Katze schnurrt;Plural;Katzen
      """
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/karten/" weiter
    Und es gibt 4 Karten

  Szenario: Die Kopfzeile wird auf Wunsch übersprungen
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/import/" die Datei "karten.csv" mit Kopfzeile hochlade:
      """
      Begriff;Definition
      Hund;dog
      """
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/karten/" weiter
    Und es gibt 3 Karten

  Szenario: Vorhandene Begriffe werden beim Import übersprungen
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/import/" die Datei "karten.csv" hochlade:
      """
      Haus;neu
      Hund;dog
      """
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/karten/" weiter
    Und es gibt 3 Karten
    Und die Karte "Haus" hat die Definition "house"

  Szenario: Zeilen mit fehlender Definition werden gemeldet, die übrigen importiert
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/import/" die Datei "karten.csv" hochlade:
      """
      Hund;dog
      nur-eine-spalte
      """
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Zeile 2"
    Und es gibt 3 Karten

  Szenario: Eine Datei, die kein UTF-8 ist, wird gemeldet
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/import/" die Datei "karten.csv" in Latin-1 hochlade:
      """
      Hündchen;dog
      """
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Fehler beim Lesen der Datei"
    Und es gibt 2 Karten

  Szenario: Ohne Datei zeigt die Seite das Formular erneut
    Wenn ich an "/lernblock/{block:Vokabeln}/karten/import/" ohne Datei hochlade
    Dann antwortet der Dienst mit Status 200
    Und es gibt 2 Karten

  Szenario: Der Import ohne CSRF-Token wird abgewiesen
    Wenn ich ohne CSRF-Token an "/lernblock/{block:Vokabeln}/karten/import/" sende:
      | Feld | Wert |
      | x    | y    |
    Dann antwortet der Dienst mit Status 403
