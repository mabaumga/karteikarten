# language: de
Funktionalität: Lernmodi wählen und starten
  Der bevorzugte Modus gehört dem Konto. Passt er nicht zum Block (rückwärts ohne beidseitigen
  Block, Multiple Choice mit weniger als vier Karten), startet „klassisch“. Unbekannte Modi
  werden ignoriert.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
    Und es gibt den beidseitigen Lernblock "Vier"
    Und der Lernblock "Vier" enthält die Karten:
      | Begriff | Definition |
      | a       | alpha      |
      | b       | beta       |
      | c       | gamma      |
      | d       | delta      |
    Und ich bin "lena"

  Szenariogrundriss: Der Startmodus hängt an Wahl und Block
    Angenommen ich habe den Modus "<gewaehlt>" gewählt
    Dann startet der Lernblock "<block>" im Modus "<start>"

    Beispiele:
      | gewaehlt        | block    | start           |
      | klassisch       | Vokabeln | klassisch       |
      | tippen          | Vokabeln | tippen          |
      | rueckwaerts     | Vokabeln | klassisch       |
      | rueckwaerts     | Vier     | rueckwaerts     |
      | multiple_choice | Vokabeln | klassisch       |
      | multiple_choice | Vier     | multiple_choice |

  Szenario: Die Wahl eines Modus wird am Konto gespeichert
    Wenn ich am Lernblock "Vokabeln" den Modus "tippen" wähle
    Dann der bevorzugte Modus von "lena" ist "tippen"

  Szenario: Ein unbekannter Modus wird ignoriert
    Wenn ich am Lernblock "Vokabeln" den Modus "zauber" wähle
    Dann der bevorzugte Modus von "lena" ist "klassisch"

  Szenario: Die Modusauswahl zeigt, was am Block möglich ist
    Dann am Lernblock "Vokabeln" sind die Modi "klassisch, tippen" möglich
    Und am Lernblock "Vier" sind die Modi "klassisch, tippen, rueckwaerts, multiple_choice" möglich

  Szenario: Alles zusammen lernen geht ohne gewählte Blöcke nicht
    Dann kann "lena" nicht alles zusammen lernen

  Szenario: Alles zusammen lernen kennt kein Rückwärts
    Angenommen das Konto "lena" hat den Lernblock "Vier" gewählt
    Und ich habe den Modus "rueckwaerts" gewählt
    Dann lernt "lena" alles zusammen im Modus "klassisch"
