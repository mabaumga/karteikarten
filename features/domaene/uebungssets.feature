# language: de
Funktionalität: Tests (frei zusammengestellte Übungssets)
  Ein Test gehört genau einem Konto; fremde sind unsichtbar, auch für Mitarbeiter. Die Karten
  werden verwiesen, nicht kopiert: eine Antwort im Test stellt die Karte im Herkunftsblock weiter.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt den Mitarbeiter "chef"
    Und es gibt den Lernblock "Unit 1"
    Und der Lernblock "Unit 1" enthält die Karten:
      | Begriff | Definition |
      | house   | Haus       |
      | tree    | Baum       |
    Und ich bin "lena"

  Szenario: Ein Test wird angelegt
    Wenn ich den Test "Klassenarbeit" anlege
    Dann "lena" hat die Tests "Klassenarbeit"

  Szenario: Ein Test ohne Namen wird abgewiesen
    Wenn ich den Test "  " anlege
    Dann die Meldung ist "ohne Namen"

  Szenario: Ein doppelter Name im eigenen Konto wird abgewiesen
    Angenommen es gibt den Test "Klassenarbeit" von "lena"
    Wenn ich den Test "Klassenarbeit" anlege
    Dann die Meldung ist "„Klassenarbeit“ gibt es schon."

  Szenario: Derselbe Name in einem anderen Konto ist erlaubt
    Angenommen es gibt den Test "Klassenarbeit" von "chef"
    Wenn ich den Test "Klassenarbeit" anlege
    Dann "lena" hat die Tests "Klassenarbeit"

  Szenario: Auch ein Mitarbeiter sieht fremde Tests nicht
    Angenommen es gibt den Test "Geheim" von "lena"
    Und ich bin "chef"
    Dann der Test "Geheim" ist für "chef" unsichtbar

  Szenario: Karten aus einem Block übernehmen, doppelte bleiben einmal
    Angenommen es gibt den Test "Klassenarbeit" von "lena"
    Wenn ich aus dem Lernblock "Unit 1" die Karten "house" in den Test "Klassenarbeit" übernehme
    Und ich aus dem Lernblock "Unit 1" die Karten "house, tree" in den Test "Klassenarbeit" übernehme
    Dann die Übernahme meldet 1 neue Karten
    Und der Test "Klassenarbeit" enthält die Karten "house, tree"

  Szenario: Übernehmen in einen neuen Test legt ihn an
    Wenn ich aus dem Lernblock "Unit 1" die Karten "tree" in den neuen Test "Neu" übernehme
    Dann der Test "Neu" enthält die Karten "tree"

  Szenario: Übernehmen in einen fremden Test gibt es nicht
    Angenommen es gibt den Test "Fremd" von "chef"
    Wenn ich aus dem Lernblock "Unit 1" die Karten "tree" in den Test "Fremd" übernehme
    Dann die Übernahme findet nichts
    Und der Test "Fremd" enthält die Karten ""

  Szenario: Eine Karte aus dem Test nehmen lässt die Karte bestehen
    Angenommen es gibt den Test "Klassenarbeit" von "lena"
    Und ich aus dem Lernblock "Unit 1" die Karten "house, tree" in den Test "Klassenarbeit" übernehme
    Wenn ich die Karte "house" aus dem Test "Klassenarbeit" nehme
    Dann der Test "Klassenarbeit" enthält die Karten "tree"
    Und der Lernblock "Unit 1" hat 2 Karten

  Szenario: Eine Antwort im Test stellt die Karte im Herkunftsblock weiter
    Angenommen es gibt den Test "Klassenarbeit" von "lena"
    Und ich aus dem Lernblock "Unit 1" die Karten "house" in den Test "Klassenarbeit" übernehme
    Wenn ich den Test "Klassenarbeit" im Modus "klassisch" abfrage
    Und ich die gezeigte Karte richtig beantworte
    Dann die Karte "house" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig

  Szenario: Rückwärts im Test nur, wenn alle Karten beidseitig sind
    Angenommen es gibt den Test "Klassenarbeit" von "lena"
    Und ich aus dem Lernblock "Unit 1" die Karten "house" in den Test "Klassenarbeit" übernehme
    Wenn ich den Test "Klassenarbeit" im Modus "rueckwaerts" abfrage
    Dann die Testabfrage geht weiter mit "klassisch"

  Szenario: Das Zurücksetzen stellt die Karten des Tests auf heute fällig
    Angenommen es gibt den Test "Klassenarbeit" von "lena"
    Und ich aus dem Lernblock "Unit 1" die Karten "house" in den Test "Klassenarbeit" übernehme
    Und die Karte "house" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
    Und die Karte "tree" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
    Wenn ich den Test "Klassenarbeit" zurücksetze
    Dann die Karte "house" steht für "lena" in Stufe 3 und ist in 0 Tagen fällig
    Und die Karte "tree" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig

  Szenario: Ein gelöschter Test ist weg, die Karten bleiben
    Angenommen es gibt den Test "Klassenarbeit" von "lena"
    Wenn ich den Test "Klassenarbeit" lösche
    Dann "lena" hat die Tests ""
    Und der Lernblock "Unit 1" hat 2 Karten
