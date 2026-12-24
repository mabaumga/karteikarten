# language: de
Funktionalität: Eingetippte Antworten prüfen
  Nachsichtig bei Groß- und Kleinschreibung, Leerzeichen, Satzzeichen am Rand und Klammerzusätzen.
  Alternativen (Komma, Schrägstrich, Semikolon, „oder“) zählen je für sich. Fehlen nur Akzente
  oder der Artikel, ist das Ergebnis „fast“ und zählt als richtig.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt den Lernblock "Tippen"
    Und der Lernblock "Tippen" enthält die Karten:
      | Begriff | Definition    |
      | Hund    | der Hund      |
      | cafe    | le café       |
      | gehen   | laufen, gehen |
    Und ich bin "lena"

  Szenariogrundriss: Die Tipp-Antwort wird geprüft
    Wenn ich "<eingabe>" zur Karte "<karte>" <richtung> tippe
    Dann das Prüfergebnis ist "<ergebnis>", zählt als "<richtig>", Lösung "<loesung>"

    Beispiele:
      | karte | eingabe  | richtung    | ergebnis | richtig | loesung       |
      | Hund  | der Hund |             | richtig  | ja      | der Hund      |
      | Hund  | DER HUND |             | richtig  | ja      | der Hund      |
      | Hund  | Hund     |             | fast     | ja      | der Hund      |
      | Hund  | Katze    |             | falsch   | nein    | der Hund      |
      | Hund  |          |             | falsch   | nein    | der Hund      |
      | Hund  | Hund     | rückwärts   | richtig  | ja      | Hund          |
      | cafe  | le cafe  |             | fast     | ja      | le café       |
      | cafe  | café     |             | fast     | ja      | le café       |
      | gehen | laufen   |             | richtig  | ja      | laufen, gehen |
      | gehen | gehen    |             | richtig  | ja      | laufen, gehen |

  Szenario: Eine fast richtige Tipp-Antwort stellt die Karte weiter
    Wenn ich "Hund" zur Karte "Hund" tippe
    Dann die Karte "Hund" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und die letzte Antwort von "lena" hat den Modus "tippen"

  Szenario: Eine falsche Tipp-Antwort stellt die Karte zurück
    Angenommen die Karte "Hund" steht für "lena" in Stufe 3 und ist in 0 Tagen fällig
    Wenn ich "Katze" zur Karte "Hund" tippe
    Dann die Karte "Hund" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig
