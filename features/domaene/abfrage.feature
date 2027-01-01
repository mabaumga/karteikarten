# language: de
Funktionalität: Abfrage, Kartenauswahl und kombiniertes Lernen
  Abgefragt werden die fälligen Karten, niedrige Stufe zuerst, innerhalb einer Stufe zufällig.
  Die zuletzt gezeigte Karte kommt nicht direkt noch einmal, solange es eine andere gibt. Jeder
  Angemeldete darf jeden Block üben. Die temporäre Kartenauswahl liegt in der Sitzung.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
      | Baum    | tree       |
      | Hund    | dog        |
    Und ich bin "lena"

  Szenario: Das Abfragen legt für jede Karte den Lernstand an
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Karte "Baum" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig
    Und die Karte "Hund" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig
    Und die Abfrage zeigt eine Karte mit Stufe 1
    Und es sind noch 3 Karten fällig

  Szenario: Eine Karte, die erst morgen fällig ist, wird nicht abgefragt
    Angenommen die Karte "Haus" steht für "lena" in Stufe 3 und ist in 1 Tagen fällig
    Und die Karte "Baum" steht für "lena" in Stufe 3 und ist in 1 Tagen fällig
    Und die Karte "Hund" steht für "lena" in Stufe 3 und ist in -1 Tagen fällig
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Abfrage zeigt die Karte "Hund"

  Szenario: Niedrige Stufe zuerst
    Angenommen die Karte "Haus" steht für "lena" in Stufe 4 und ist in 0 Tagen fällig
    Und die Karte "Baum" steht für "lena" in Stufe 2 und ist in 0 Tagen fällig
    Und die Karte "Hund" steht für "lena" in Stufe 5 und ist in 0 Tagen fällig
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Abfrage zeigt die Karte "Baum"

  Szenario: Die zuletzt gezeigte Karte kommt nicht sofort wieder
    Angenommen die Karte "Haus" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig
    Und die Karte "Baum" steht für "lena" in Stufe 2 und ist in 0 Tagen fällig
    Und die Karte "Hund" steht für "lena" in Stufe 3 und ist in 3 Tagen fällig
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Und ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Abfrage zeigt die Karte "Baum"

  Szenario: Bleibt nur die zuletzt gezeigte, kommt sie wieder
    Angenommen die Karte "Haus" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig
    Und die Karte "Baum" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und die Karte "Hund" steht für "lena" in Stufe 3 und ist in 3 Tagen fällig
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Und ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Abfrage zeigt die Karte "Haus"

  Szenario: Nichts fällig heißt fertig
    Angenommen die Karte "Haus" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und die Karte "Baum" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und die Karte "Hund" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Abfrage ist fertig

  Szenario: Rückwärts nur im beidseitigen Block
    Wenn ich den Lernblock "Vokabeln" im Modus "rueckwaerts" abfrage
    Dann die Abfrage führt zurück zur Blockseite
    Und die Karte "Haus" hat für "lena" keinen Lernstand

  Szenario: Rückwärts tippen fragt im einseitigen Block vorwärts
    Wenn ich den Lernblock "Vokabeln" im Modus "tippen" rückwärts abfrage
    Dann die Abfrage fragt nach dem Begriff

  Szenario: Rückwärts tippen im beidseitigen Block fragt die Definition
    Angenommen es gibt den beidseitigen Lernblock "Zweiseitig"
    Und der Lernblock "Zweiseitig" enthält die Karten:
      | Begriff | Definition |
      | Baum    | tree       |
    Wenn ich den Lernblock "Zweiseitig" im Modus "tippen" rückwärts abfrage
    Dann die Abfrage fragt "tree"

  Szenario: Multiple Choice braucht vier Karten und legt dann keinen Lernstand an
    Wenn ich den Lernblock "Vokabeln" im Modus "multiple_choice" abfrage
    Dann die Abfrage braucht mehr Karten
    Und die Karte "Haus" hat für "lena" keinen Lernstand

  Szenario: Multiple Choice zeigt die richtige Antwort und drei Ablenker
    Angenommen der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Katze   | cat        |
      | Maus    | mouse      |
    Wenn ich den Lernblock "Vokabeln" im Modus "multiple_choice" abfrage
    Dann die Abfrage bietet 4 Antworten, eine davon richtig

  Szenario: Die Leiste hält die Gesamtzahl der Sitzung fest
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Und ich die gezeigte Karte richtig beantworte
    Und ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Leiste steht bei 1 von 3

  Szenario: Eine Auswahl beschränkt die Abfrage auf die gewählten Karten
    Wenn ich im Lernblock "Vokabeln" die Karten "Hund" auswähle
    Dann die Auswahl ist gespeichert mit 1 von 3 Karten
    Wenn ich den Lernblock "Vokabeln" im Modus "klassisch" abfrage
    Dann die Abfrage zeigt die Karte "Hund"
    Und die Karte "Haus" hat für "lena" keinen Lernstand

  Szenario: Die vollständige Auswahl hebt die Auswahl auf
    Wenn ich im Lernblock "Vokabeln" die Karten "Haus, Baum, Hund" auswähle
    Dann die Auswahl ist aufgehoben

  Szenario: Eine Auswahl ohne Karte des Blocks wird abgewiesen
    Wenn ich im Lernblock "Vokabeln" die Karten "" auswähle
    Dann die Auswahl wird abgewiesen

  Szenario: Das Zurücksetzen betrifft bei aktiver Auswahl nur die gewählten Karten
    Angenommen die Karte "Haus" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Und die Karte "Hund" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Und ich im Lernblock "Vokabeln" die Karten "Hund" auswähle
    Wenn ich den Lernblock "Vokabeln" zurücksetze
    Dann die Karte "Hund" steht für "lena" in Stufe 4 und ist in 0 Tagen fällig
    Und die Karte "Haus" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig

  Szenario: Die Kartenauswahl gruppiert nach Stufe und markiert Problemkarten
    Angenommen die Karte "Haus" steht für "lena" in Stufe 2 und ist in 0 Tagen fällig
    Und ich die Karte "Hund" falsch beantworte
    Wenn ich die Kartenauswahl des Lernblocks "Vokabeln" nur mit Problemkarten öffne
    Dann die Kartenauswahl zeigt Stufe 1 mit "Hund, Baum" und Stufe 2 mit "Haus"
    Und in der Kartenauswahl sind "Hund" gewählt

  Szenario: Kombiniert zählen nur die gewählten Blöcke des Kontos
    Angenommen es gibt den Lernblock "Fremd"
    Und der Lernblock "Fremd" enthält die Karten:
      | Begriff | Definition |
      | Igel    | hedgehog   |
    Und das Konto "lena" hat den Lernblock "Vokabeln" gewählt
    Und das Konto "tom" hat den Lernblock "Fremd" gewählt
    Wenn ich die Blöcke "Vokabeln, Fremd" zusammen im Modus "klassisch" abfrage
    Dann die kombinierte Abfrage umfasst die Blöcke "Vokabeln"

  Szenario: Kombiniert ohne gewählten Block geht zurück zur Auswahl
    Wenn ich die Blöcke "Vokabeln" zusammen im Modus "klassisch" abfrage
    Dann die kombinierte Abfrage hat keine Blöcke

  Szenario: Das kombinierte Zurücksetzen lässt fremde Blöcke unberührt
    Angenommen es gibt den Lernblock "Fremd"
    Und der Lernblock "Fremd" enthält die Karten:
      | Begriff | Definition |
      | Igel    | hedgehog   |
    Und das Konto "lena" hat den Lernblock "Vokabeln" gewählt
    Und die Karte "Haus" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
    Und die Karte "Igel" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
    Wenn ich die Blöcke "Vokabeln, Fremd" zusammen zurücksetze
    Dann die Karte "Haus" steht für "lena" in Stufe 3 und ist in 0 Tagen fällig
    Und die Karte "Igel" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
