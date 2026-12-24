# language: de
Funktionalität: Kombiniertes Lernen über mehrere Blöcke
  ``?bloecke=1,2`` wählt Blöcke; berücksichtigt werden nur Blöcke, die das Konto gewählt hat.
  Ohne (gültige) Blöcke geht es zurück zur Auswahl.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt den Lernblock "A"
    Und es gibt den Lernblock "B"
    Und es gibt den Lernblock "Fremd"
    Und der Lernblock "A" enthält die Karten:
      | Begriff | Definition |
      | a1      | eins       |
      | a2      | zwei       |
    Und der Lernblock "B" enthält die Karten:
      | Begriff | Definition |
      | b1      | drei       |
      | b2      | vier       |
    Und der Lernblock "Fremd" enthält die Karten:
      | Begriff | Definition |
      | f1      | fuenf      |
    Und das Konto "lena" hat den Lernblock "A" gewählt
    Und das Konto "lena" hat den Lernblock "B" gewählt
    Und ich bin als "lena" angemeldet

  Szenario: Die Auswahl zeigt die gewählten Blöcke
    Wenn ich "/lernen/kombiniert/auswahl/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "A"
    Und die Antwort enthält den Text "Fremd" nicht

  Szenario: Lernen alles führt zu den gewählten Blöcken im Modus klassisch
    Wenn ich "/lernen/alles/" abrufe
    Dann die Weiterleitung beginnt mit "/lernen/kombiniert/?bloecke="

  Szenario: Lernen alles im Modus Eintippen
    Angenommen ich habe den Modus "tippen" gewählt
    Wenn ich "/lernen/alles/" abrufe
    Dann die Weiterleitung beginnt mit "/lernen/kombiniert/tippen/?bloecke="

  Szenario: Lernen alles im Modus Multiple Choice
    Angenommen ich habe den Modus "multiple_choice" gewählt
    Wenn ich "/lernen/alles/" abrufe
    Dann die Weiterleitung beginnt mit "/lernen/kombiniert/multiple-choice/?bloecke="

  Szenario: Rückwärts kennt keine kombinierte Abfrage und fällt auf klassisch zurück
    Angenommen ich habe den Modus "rueckwaerts" gewählt
    Wenn ich "/lernen/alles/" abrufe
    Dann die Weiterleitung beginnt mit "/lernen/kombiniert/?bloecke="

  Szenario: Ohne gewählte Blöcke führt Lernen alles zur Blockauswahl
    Angenommen es gibt das Konto "leer"
    Und ich bin als "leer" angemeldet
    Wenn ich "/lernen/alles/" abrufe
    Dann der Dienst leitet nach "/meine-lernbloecke/" weiter

  Szenario: Die kombinierte Abfrage zeigt eine Karte aus den Blöcken
    Wenn ich "/lernen/kombiniert/?bloecke={block:A},{block:B}" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "4 &uuml;brig"

  Szenario: Fremde, nicht gewählte Blöcke zählen nicht mit
    Wenn ich "/lernen/kombiniert/?bloecke={block:A},{block:Fremd}" abrufe
    Dann die Antwort enthält den Text "2 &uuml;brig"

  Szenario: Ohne Blockangabe geht es zur Auswahl
    Wenn ich "/lernen/kombiniert/" abrufe
    Dann der Dienst leitet nach "/lernen/kombiniert/auswahl/" weiter

  Szenario: Nur nicht gewählte Blöcke gehen zur Auswahl
    Wenn ich "/lernen/kombiniert/?bloecke={block:Fremd}" abrufe
    Dann der Dienst leitet nach "/lernen/kombiniert/auswahl/" weiter

  Szenario: Unsinn in den Blockangaben wird übergangen
    Wenn ich "/lernen/kombiniert/?bloecke=abc,,x" abrufe
    Dann der Dienst leitet nach "/lernen/kombiniert/auswahl/" weiter

  Szenario: Multiple Choice kombiniert braucht vier Karten in Summe
    Wenn ich "/lernen/kombiniert/multiple-choice/?bloecke={block:A}" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Mindestens 4 Karten insgesamt"

  Szenario: Multiple Choice kombiniert läuft mit vier Karten
    Wenn ich "/lernen/kombiniert/multiple-choice/?bloecke={block:A},{block:B}" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "4 &uuml;brig"

  Szenario: Eintippen kombiniert läuft
    Wenn ich "/lernen/kombiniert/tippen/?bloecke={block:A},{block:B}" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Sind alle Karten erledigt, zeigt die kombinierte Abfrage das Ende
    Angenommen die Karte "a1" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und die Karte "a2" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Wenn ich "/lernen/kombiniert/?bloecke={block:A}" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "&uuml;brig" nicht

  Szenario: Das kombinierte Zurücksetzen stellt die gewählten Blöcke auf heute fällig
    Angenommen die Karte "a1" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich an "/lernen/kombiniert/zuruecksetzen/" sende:
      | Feld    | Wert          |
      | bloecke | {block:A}     |
      | modus   | tippen        |
    Dann der Dienst leitet nach "/lernen/kombiniert/tippen/?bloecke={block:A}" weiter
    Und die Karte "a1" steht für "lena" in Stufe 4 und ist in 0 Tagen fällig

  Szenario: Das kombinierte Zurücksetzen lässt fremde Blöcke unberührt
    Angenommen die Karte "f1" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich an "/lernen/kombiniert/zuruecksetzen/" sende:
      | Feld    | Wert          |
      | bloecke | {block:Fremd} |
    Dann die Karte "f1" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
