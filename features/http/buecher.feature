# language: de
Funktionalität: Bücher und Kapitel (nur Mitarbeiter)
  Die Hierarchie Buch, Kapitel, Lernblock. Buch und Kapitel lassen sich nur löschen, solange kein
  Lernblock daran hängt; sonst bleibt alles, und eine Meldung erscheint auf der Folgeseite.

  Grundlage:
    Angenommen es gibt das Konto "chef" als Mitarbeiter
    Und es gibt das Buch "Green Line"
    Und das Buch "Green Line" hat das Kapitel "Unit 1"
    Und ich bin als Mitarbeiter "chef" angemeldet

  Szenario: Die Bücherliste zeigt Bücher und Kapitel
    Wenn ich "/buecher/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Green Line"

  Szenario: Ein Buch wird angelegt
    Wenn ich an "/buecher/neu/" sende:
      | Feld   | Wert      |
      | name   | Access    |
      | band   | 2         |
      | verlag | Cornelsen |
    Dann die Weiterleitung beginnt mit "/buecher/"
    Und es gibt 2 Bücher
    Und das Buch "Access" hat in der Datenbank den Band "2" und den Verlag "Cornelsen"

  Szenario: Ein Buch ohne Namen wird abgewiesen
    Wenn ich an "/buecher/neu/" sende:
      | Feld | Wert |
      | name |      |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "braucht einen Namen"
    Und es gibt 1 Bücher

  Szenario: Ein Buch mit gleichem Namen und Band wird abgewiesen
    Wenn ich an "/buecher/neu/" sende:
      | Feld | Wert       |
      | name | Green Line |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "gibt es schon"
    Und es gibt 1 Bücher

  Szenario: Derselbe Name mit anderem Band ist erlaubt
    Wenn ich an "/buecher/neu/" sende:
      | Feld | Wert       |
      | name | Green Line |
      | band | 2          |
    Dann es gibt 2 Bücher

  Szenario: Ein Buch wird bearbeitet
    Wenn ich an "/buecher/{buch:Green Line}/bearbeiten/" sende:
      | Feld   | Wert     |
      | name   | Red Line |
      | band   | 3        |
      | verlag | Klett    |
    Dann der Dienst leitet nach "/buecher/{buch:Green Line}/" weiter
    Und das Buch "Red Line" hat in der Datenbank den Band "3" und den Verlag "Klett"

  Szenario: Das Buchdetail zeigt Kapitel und Blöcke
    Wenn ich "/buecher/{buch:Green Line}/" abrufe
    Dann die Antwort enthält den Text "Unit 1"

  Szenario: Ein leeres Buch wird gelöscht
    Wenn ich "/buecher/{buch:Green Line}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/buecher/" weiter
    Und es gibt 0 Bücher
    Und es gibt 0 Kapitel

  Szenario: Ein Buch mit belegtem Kapitel wird nicht gelöscht
    Angenommen es gibt den Lernblock "Vokabeln" im Kapitel "Unit 1"
    Wenn ich "/buecher/{buch:Green Line}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/buecher/{buch:Green Line}/" weiter
    Und es gibt 1 Bücher
    Und es gibt 1 Lernblöcke

  Szenario: Ein Kapitel wird angelegt
    Wenn ich an "/buecher/{buch:Green Line}/kapitel/neu/" sende:
      | Feld         | Wert   |
      | name         | Unit 2 |
      | beschreibung | Reisen |
      | reihenfolge  | 2      |
    Dann der Dienst leitet nach "/buecher/{buch:Green Line}/" weiter
    Und es gibt 2 Kapitel
    Und das Kapitel "Unit 2" hat in der Datenbank die Reihenfolge 2

  Szenario: Ohne Reihenfolge wird 0 gespeichert
    Wenn ich an "/buecher/{buch:Green Line}/kapitel/neu/" sende:
      | Feld | Wert   |
      | name | Unit 2 |
    Dann das Kapitel "Unit 2" hat in der Datenbank die Reihenfolge 0

  Szenario: Ein Kapitel ohne Namen wird abgewiesen
    Wenn ich an "/buecher/{buch:Green Line}/kapitel/neu/" sende:
      | Feld | Wert |
      | name |      |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "braucht einen Namen"

  Szenario: Ein doppeltes Kapitel im selben Buch wird abgewiesen
    Wenn ich an "/buecher/{buch:Green Line}/kapitel/neu/" sende:
      | Feld | Wert   |
      | name | Unit 1 |
    Dann antwortet der Dienst mit Status 200
    Und es gibt 1 Kapitel

  Szenario: Ein Kapitel wird bearbeitet
    Wenn ich an "/kapitel/{kapitel:Unit 1}/bearbeiten/" sende:
      | Feld        | Wert     |
      | name        | Unit Eins |
      | reihenfolge | 5        |
    Dann der Dienst leitet nach "/buecher/{buch:Green Line}/" weiter
    Und das Kapitel "Unit Eins" hat in der Datenbank die Reihenfolge 5

  Szenario: Ein leeres Kapitel wird gelöscht
    Wenn ich "/kapitel/{kapitel:Unit 1}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/buecher/{buch:Green Line}/" weiter
    Und es gibt 0 Kapitel

  Szenario: Ein Kapitel mit Lernblöcken wird nicht gelöscht
    Angenommen es gibt den Lernblock "Vokabeln" im Kapitel "Unit 1"
    Wenn ich "/kapitel/{kapitel:Unit 1}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/buecher/{buch:Green Line}/" weiter
    Und es gibt 1 Kapitel

  Szenario: Das Anlegen ohne CSRF-Token wird abgewiesen
    Wenn ich ohne CSRF-Token an "/buecher/neu/" sende:
      | Feld | Wert   |
      | name | Access |
    Dann antwortet der Dienst mit Status 403
    Und es gibt 1 Bücher
