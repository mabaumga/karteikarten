# language: de
Funktionalität: Lernen nach Leitner
  Fünf Stufen. Richtig: eine Stufe weiter (höchstens 5), fällig nach 2, 4, 7, 14, 14 Tagen für
  Stufe 2 bis 5. Falsch: zurück auf Stufe 1, sofort wieder fällig. Der Lernstand gehört dem Konto,
  nicht dem Block: ``BenutzerKarteStatus`` entsteht beim ersten Ansehen einer Karte. Jeder
  Angemeldete darf jeden Lernblock ansehen und üben (kein Eigentum am Block, nur am Lernstand).

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
    Und ich bin als "lena" angemeldet

  Szenario: Der Lernblock-Detail zeigt Name und Karten ohne Auswahl
    Wenn ich "/lernblock/{block:Vokabeln}/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Vokabeln"

  Szenario: Die klassische Abfrage zeigt die fällige Karte mit Stufe 1
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Haus"
    Und die Antwort enthält den Text "Stufe 1 von 5"

  Szenario: Das Ansehen einer Karte legt den Lernstand des Kontos an
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann die Karte "Haus" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig

  Szenario: Eine Karte, die erst morgen fällig ist, wird nicht abgefragt
    Angenommen die Karte "Haus" steht für "lena" in Stufe 3 und ist in 1 Tagen fällig
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Fertig! - Vokabeln"

  Szenario: Eine Karte, die gestern fällig war, wird abgefragt
    Angenommen die Karte "Haus" steht für "lena" in Stufe 3 und ist in -1 Tagen fällig
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann die Antwort enthält den Text "Stufe 3 von 5"

  Szenario: Rückwärts lernen geht nur im beidseitigen Block
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/rueckwaerts/" abrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/" weiter

  Szenario: Im beidseitigen Block läuft die Rückwärts-Abfrage
    Angenommen es gibt den beidseitigen Lernblock "Zweiseitig"
    Und der Lernblock "Zweiseitig" enthält die Karten:
      | Begriff | Definition |
      | Baum    | tree       |
    Wenn ich "/lernblock/{block:Zweiseitig}/lernen/rueckwaerts/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "tree"

  Szenario: Multiple Choice braucht mindestens vier Karten im Block
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/multiple-choice/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Mindestens 4 Karten"

  Szenario: Multiple Choice zeigt bei vier Karten die Antwortmöglichkeiten
    Angenommen es gibt den Lernblock "Vier"
    Und der Lernblock "Vier" enthält die Karten:
      | Begriff | Definition |
      | a       | alpha      |
      | b       | beta       |
      | c       | gamma      |
      | d       | delta      |
    Wenn ich "/lernblock/{block:Vier}/lernen/multiple-choice/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "alpha"
    Und die Antwort enthält den Text "delta"

  Szenario: Die Tipp-Abfrage zeigt die Frage
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/tippen/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Haus"

  Szenario: Die Tipp-Richtung rückwärts fragt im einseitigen Block weiter vorwärts
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/tippen/?richtung=rueckwaerts" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Haus"

  Szenario: Eine Abfrage ohne Karten im Block ist fertig
    Angenommen es gibt den Lernblock "Leer"
    Wenn ich "/lernblock/{block:Leer}/lernen/klassisch/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Fertig! - Leer"

  # --- Lernmodus wählen und starten ------------------------------------------------------

  Szenario: Die Modusauswahl zeigt die vier Modi
    Wenn ich "/lernblock/{block:Vokabeln}/modus/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Klassisch"
    Und die Antwort enthält den Text "Eintippen"
    Und die Antwort enthält den Text "Multiple Choice"

  Szenario: Die Wahl eines Modus wird am Konto gespeichert
    Wenn ich an "/lernblock/{block:Vokabeln}/modus/" sende:
      | Feld  | Wert   |
      | modus | tippen |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/" weiter
    Und der bevorzugte Modus von "lena" ist "tippen"

  Szenario: Ein unbekannter Modus wird ignoriert
    Wenn ich an "/lernblock/{block:Vokabeln}/modus/" sende:
      | Feld  | Wert  |
      | modus | zauber |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/" weiter
    Und der bevorzugte Modus von "lena" ist "klassisch"

  Szenario: Der Start ohne Wahl öffnet die klassische Abfrage
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/" abrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/lernen/klassisch/" weiter

  Szenario: Der Start nach Wahl von Eintippen öffnet die Tipp-Abfrage
    Angenommen ich habe den Modus "tippen" gewählt
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/" abrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/lernen/tippen/" weiter

  Szenario: Rückwärts ohne beidseitigen Block fällt auf klassisch zurück
    Angenommen ich habe den Modus "rueckwaerts" gewählt
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/" abrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/lernen/klassisch/" weiter

  Szenario: Multiple Choice mit weniger als vier Karten fällt auf klassisch zurück
    Angenommen ich habe den Modus "multiple_choice" gewählt
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/" abrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/lernen/klassisch/" weiter

  # --- Antworten verbuchen -----------------------------------------------------------------

  Szenario: Eine richtige Antwort stellt die Karte auf Stufe 2
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert       |
      | richtig | true       |
      | modus   | klassisch  |
    Dann antwortet der Dienst mit Status 200
    Und das Feld "success" ist "True"
    Und das Feld "neues_fach" ist "2"
    Und die Karte "Haus" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig

  Szenario: Eine falsche Antwort stellt die Karte auf Stufe 1 und sofort fällig
    Angenommen die Karte "Haus" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert  |
      | richtig | false |
    Dann das Feld "neues_fach" ist "1"
    Und die Karte "Haus" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig

  Szenario: Ohne Angabe zählt die Antwort als falsch
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" ohne Eingaben sende
    Dann das Feld "neues_fach" ist "1"
    Und es gibt 1 Lernergebnisse für "lena", davon 0 richtige

  Szenariogrundriss: Die Leitner-Intervalle je Stufe
    Angenommen die Karte "Haus" steht für "lena" in Stufe <von> und ist in 0 Tagen fällig
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert |
      | richtig | true |
    Dann das Feld "neues_fach" ist "<nach>"
    Und die Karte "Haus" steht für "lena" in Stufe <nach> und ist in <tage> Tagen fällig

    Beispiele:
      | von | nach | tage |
      | 1   | 2    | 2    |
      | 2   | 3    | 4    |
      | 3   | 4    | 7    |
      | 4   | 5    | 14   |
      | 5   | 5    | 14   |

  Szenario: Eine Antwort schreibt Lernergebnis, Tages- und Gesamtstatistik
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert      |
      | richtig | true      |
      | modus   | klassisch |
    Dann es gibt 1 Lernergebnisse für "lena", davon 1 richtige
    Und die Tagesstatistik von "lena" zählt 1 gelernte, 1 richtige und 0 falsche
    Und die Statistik von "lena" zählt 1 gelernte und 1 richtige Antworten
    Und die Statistik von "lena" hat die Serie 1

  Szenario: Eine falsche Antwort zählt als gelernt, aber nicht als richtig
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert  |
      | richtig | false |
    Dann die Statistik von "lena" zählt 1 gelernte und 0 richtige Antworten
    Und die Tagesstatistik von "lena" zählt 1 gelernte, 0 richtige und 1 falsche
    Und die Statistik von "lena" hat die Serie 0

  Szenario: Der Modus der Antwort wird ungeprüft gespeichert
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert       |
      | richtig | true       |
      | modus   | multiple_choice |
    Dann das letzte Lernergebnis von "lena" hat den Modus "multiple_choice"

  Szenario: Die Antwort ohne CSRF-Token wird abgewiesen und ändert nichts
    Wenn ich ohne CSRF-Token an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert |
      | richtig | true |
    Dann antwortet der Dienst mit Status 403
    Und es gibt 0 Lernergebnisse für "lena", davon 0 richtige

  # --- Eintippen --------------------------------------------------------------------------

  Szenariogrundriss: Die Tipp-Antwort wird serverseitig geprüft
    Angenommen es gibt den Lernblock "Tippen"
    Und der Lernblock "Tippen" enthält die Karten:
      | Begriff | Definition        |
      | Hund    | der Hund          |
      | cafe    | le café           |
      | gehen   | laufen, gehen     |
    Wenn ich an "/api/karte/{karte:<karte>}/tippen/" sende:
      | Feld    | Wert       |
      | eingabe | <eingabe>  |
      | richtung | <richtung> |
    Dann antwortet der Dienst mit Status 200
    Und das Feld "ergebnis" ist "<ergebnis>"
    Und das Feld "richtig" ist "<richtig>"
    Und das Feld "loesung" ist "<loesung>"

    Beispiele:
      | karte | eingabe   | richtung    | ergebnis | richtig | loesung       |
      | Hund  | der Hund  |             | richtig  | True    | der Hund      |
      | Hund  | DER HUND  |             | richtig  | True    | der Hund      |
      | Hund  | Hund      |             | fast     | True    | der Hund      |
      | Hund  | Katze     |             | falsch   | False   | der Hund      |
      | Hund  |           |             | falsch   | False   | der Hund      |
      | Hund  | Hund      | rueckwaerts | richtig  | True    | Hund          |
      | cafe  | le cafe   |             | fast     | True    | le café       |
      | cafe  | café      |             | fast     | True    | le café       |
      | gehen | laufen    |             | richtig  | True    | laufen, gehen |
      | gehen | gehen     |             | richtig  | True    | laufen, gehen |

  Szenario: Eine fast richtige Tipp-Antwort zählt als richtig
    Angenommen es gibt den Lernblock "Tippen"
    Und der Lernblock "Tippen" enthält die Karten:
      | Begriff | Definition |
      | Hund    | der Hund   |
    Wenn ich an "/api/karte/{karte:Hund}/tippen/" sende:
      | Feld    | Wert |
      | eingabe | Hund |
    Dann die Karte "Hund" steht für "lena" in Stufe 2
    Und das letzte Lernergebnis von "lena" hat den Modus "tippen"

  Szenario: Eine falsche Tipp-Antwort stellt die Karte zurück
    Angenommen es gibt den Lernblock "Tippen"
    Und der Lernblock "Tippen" enthält die Karten:
      | Begriff | Definition |
      | Hund    | der Hund   |
    Und die Karte "Hund" steht für "lena" in Stufe 3 und ist in 0 Tagen fällig
    Wenn ich an "/api/karte/{karte:Hund}/tippen/" sende:
      | Feld    | Wert  |
      | eingabe | Katze |
    Dann die Karte "Hund" steht für "lena" in Stufe 1

  # --- Zurücksetzen -----------------------------------------------------------------------

  Szenario: Zurücksetzen stellt alle Karten des Blocks auf heute fällig
    Angenommen die Karte "Haus" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/zuruecksetzen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/lernen/klassisch/" weiter
    Und die Karte "Haus" steht für "lena" in Stufe 4 und ist in 0 Tagen fällig

  Szenariogrundriss: Zurücksetzen kehrt in den gewählten Modus zurück
    Wenn ich an "/lernblock/{block:Vokabeln}/lernen/zuruecksetzen/" sende:
      | Feld  | Wert    |
      | modus | <modus> |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/lernen/<ziel>/" weiter

    Beispiele:
      | modus           | ziel            |
      | klassisch       | klassisch       |
      | rueckwaerts     | rueckwaerts     |
      | multiple_choice | multiple-choice |
      | tippen          | tippen          |
      | unbekannt       | klassisch       |
