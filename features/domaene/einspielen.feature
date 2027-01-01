# language: de
Funktionalität: Lerninhalte per JSON-Upload einspielen (KK-18, KK-40)
  Ein Mitarbeiter lädt eine Datei nach dem Lerninhalt-Schema hoch, sieht eine Vorschau und spielt
  sie nach Bestätigung ein. Buch, Kapitel und Block werden per Name gefunden, Karten per Begriff.
  Anders als die Django-Fassung bleiben vorhandene Karten samt Lernstand und Antworten erhalten;
  Karten, die in der Datei fehlen, werden nur auf ausdrückliche Bestätigung entfernt.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und die Datei "v1" enthält im Block "Vokabeln 1" die Karten:
      | vorne | hinten | beispiel   |
      | house | Haus   |            |
      | tree  | Baum   | a big tree |

  Szenario: Eine neue Datei legt Buch, Kapitel, Block und Karten an
    Wenn ich die Vorschau der Datei "v1" öffne
    Dann zeigt die Vorschau ein neues Buch, 1 neues Kapitel und 1 neuen Block
    Und zeigt die Vorschau 2 neue, 0 geänderte, 0 unveränderte und 0 fehlende Karten
    Und es gibt keinen Lernblock "Vokabeln 1"
    Wenn ich die Datei "v1" einspiele
    Dann enthält der Lernblock "Vokabeln 1" die Karten "house, tree"
    Und die Karte "tree" hat die Definition "Baum" und das Beispiel "a big tree"
    Und das Buch "Green Line" Band "1" gehört zum Schulfach "Englisch" und zur Jahrgangsstufe 5
    Und das Importprotokoll meldet "Erfolgreich eingespielt: 1 Blöcke, 2 Karten (2 neu, 0 geändert, 0 entfernt)"

  Szenario: Dieselbe Datei noch einmal ändert nichts und der Lernstand bleibt
    Angenommen die Datei "v1" ist eingespielt
    Und die Karte "house" steht für "lena" in Stufe 4 und ist in 3 Tagen fällig
    Wenn ich die Vorschau der Datei "v1" öffne
    Dann zeigt die Vorschau 0 neue, 0 geänderte, 2 unveränderte und 0 fehlende Karten
    Wenn ich die Datei "v1" einspiele
    Dann die Karte "house" steht für "lena" in Stufe 4 und ist in 3 Tagen fällig
    Und die Karte "house" hat dieselbe Nummer wie vorher
    Und der Lernblock "Vokabeln 1" hat 2 Karten

  Szenario: Eine geänderte Karte wird geändert, Lernstand und Antworten bleiben
    Angenommen die Datei "v1" ist eingespielt
    Und ich bin "lena"
    Und ich die Karte "tree" richtig beantworte
    Und die Datei "v2" enthält im Block "Vokabeln 1" die Karten:
      | vorne | hinten   | beispiel    |
      | house | Haus     |             |
      | tree  | der Baum | a tall tree |
    Wenn ich die Vorschau der Datei "v2" öffne
    Dann zeigt die Vorschau 0 neue, 1 geänderte, 1 unveränderte und 0 fehlende Karten
    Wenn ich die Datei "v2" einspiele
    Dann die Karte "tree" hat die Definition "der Baum" und das Beispiel "a tall tree"
    Und die Karte "tree" hat dieselbe Nummer wie vorher
    Und die Karte "tree" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und "lena" hat 1 Antworten, davon 1 richtige
    Und die Karte "tree" hat 1 Antworten

  Szenario: Eine Karte, die in der Datei fehlt, bleibt ohne Bestätigung samt Lernstand
    Angenommen die Datei "v1" ist eingespielt
    Und die Karte "tree" steht für "lena" in Stufe 3 und ist in 1 Tagen fällig
    Und die Datei "v3" enthält im Block "Vokabeln 1" die Karten:
      | vorne | hinten |
      | house | Haus   |
      | cat   | Katze  |
    Wenn ich die Vorschau der Datei "v3" öffne
    Dann zeigt die Vorschau 1 neue, 0 geänderte, 1 unveränderte und 1 fehlende Karten
    Und an den fehlenden Karten hängen 1 Lernstände und 0 Antworten
    Wenn ich die Datei "v3" einspiele
    Dann enthält der Lernblock "Vokabeln 1" die Karten "cat, house, tree"
    Und die Karte "tree" steht für "lena" in Stufe 3 und ist in 1 Tagen fällig

  Szenario: Mit Bestätigung wird die fehlende Karte samt Lernstand entfernt
    Angenommen die Datei "v1" ist eingespielt
    Und die Karte "tree" steht für "lena" in Stufe 3 und ist in 1 Tagen fällig
    Und die Datei "v3" enthält im Block "Vokabeln 1" die Karten:
      | vorne | hinten |
      | house | Haus   |
      | cat   | Katze  |
    Wenn ich die Datei "v3" einspiele und die fehlenden Karten entferne
    Dann enthält der Lernblock "Vokabeln 1" die Karten "cat, house"
    Und die Karte "tree" hat für "lena" keinen Lernstand
    Und das Importprotokoll meldet "Erfolgreich eingespielt: 1 Blöcke, 2 Karten (1 neu, 0 geändert, 1 entfernt)"

  Szenario: Die Vorschau schreibt nichts
    Wenn ich die Vorschau der Datei "v1" öffne
    Dann es gibt keinen Lernblock "Vokabeln 1"
    Und das Importprotokoll ist leer

  Szenario: Ändert sich der Bestand nach der Vorschau, wird nichts geschrieben
    Angenommen die Datei "v1" ist eingespielt
    Und die Datei "v3" enthält im Block "Vokabeln 1" die Karten:
      | vorne | hinten |
      | house | Haus   |
      | cat   | Katze  |
    Und ich die Vorschau der Datei "v3" öffne
    Und jemand die Karte "tree" in der Verwaltung löscht
    Wenn ich die gezeigte Vorschau bestätige und die fehlenden Karten entferne
    Dann ist die Vorschau veraltet und zeigt jetzt 1 neue, 0 geänderte, 1 unveränderte und 0 fehlende Karten
    Und enthält der Lernblock "Vokabeln 1" die Karten "house"

  Szenario: Scheitert ein Schritt beim Einspielen, bleibt alles, wie es war
    Angenommen die Datei "v1" ist eingespielt
    Und die Datei "v4" enthält im Block "Vokabeln 1" die Karten:
      | vorne | hinten   |
      | house | das Haus |
      | dog   | Hund     |
    Wenn ein Plan zur Datei "v4" eingespielt wird, der zuletzt eine Karte ändert, die es nicht gibt
    Dann scheitert das Einspielen
    Und enthält der Lernblock "Vokabeln 1" die Karten "house, tree"
    Und die Karte "house" hat die Definition "Haus" und das Beispiel ""

  Szenario: Ein doppelter Begriff in der Datei ergibt eine Karte mit dem letzten Inhalt
    Angenommen die Datei "doppelt" enthält im Block "Vokabeln 1" die Karten:
      | vorne | hinten   |
      | house | Haus     |
      | house | Gebäude  |
    Wenn ich die Vorschau der Datei "doppelt" öffne
    Dann nennt die Vorschau die doppelten Begriffe "house"
    Wenn ich die Datei "doppelt" einspiele
    Dann enthält der Lernblock "Vokabeln 1" die Karten "house"
    Und die Karte "house" hat die Definition "Gebäude" und das Beispiel ""

  Szenario: Ein weiterer Block kommt in das vorhandene Kapitel, der alte bleibt unberührt
    Angenommen die Datei "v1" ist eingespielt
    Und die Datei "v5" enthält im Block "Vokabeln 2" die Karten:
      | vorne | hinten |
      | sun   | Sonne  |
    Wenn ich die Vorschau der Datei "v5" öffne
    Dann zeigt die Vorschau ein vorhandenes Buch, 0 neue Kapitel und 1 neuen Block
    Wenn ich die Datei "v5" einspiele
    Dann enthält der Lernblock "Vokabeln 2" die Karten "sun"
    Und enthält der Lernblock "Vokabeln 1" die Karten "house, tree"

  Szenario: Eine ungültige Datei wird abgewiesen, ohne ihren Inhalt zu nennen
    Wenn ich eine Datei hochlade, deren Karte keine Rückseite hat
    Dann lautet der Fehler "Validierungsfehler: Unit 0, Block 0, Karte 0: Fehlendes 'hinten' Feld"
