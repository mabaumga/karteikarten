# language: de
Funktionalität: Blockauswahl und Profil
  Wählen und Abwählen betrifft nur die Zuordnung, nie den Lernstand. Entschieden wird nur über die
  Blöcke, die auf der Seite standen. Das Profil ändert Namen und bevorzugte Jahrgangsstufe.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt den Lernblock "Unit 1"
    Und es gibt den Lernblock "Brüche"
    Und es gibt den Lernblock "Ungewählt"
    Und der Lernblock "Unit 1" enthält die Karten:
      | Begriff | Definition |
      | house   | Haus       |
    Und das Konto "lena" hat den Lernblock "Unit 1" gewählt
    Und das Konto "lena" hat den Lernblock "Brüche" gewählt
    Und das Konto "tom" hat den Lernblock "Brüche" gewählt
    Und ich bin "lena"

  Szenario: Das Speichern setzt die Auswahl der sichtbaren Blöcke
    Wenn ich die Blöcke "Ungewählt" wähle, sichtbar waren "Unit 1, Brüche, Ungewählt"
    Dann "lena" hat die Blöcke "Ungewählt" gewählt

  Szenario: Ein Block, der nicht sichtbar war, bleibt unberührt
    Wenn ich die Blöcke "Unit 1" wähle, sichtbar waren "Unit 1"
    Dann "lena" hat die Blöcke "Unit 1, Brüche" gewählt

  Szenario: Ein gewählter, aber nicht sichtbarer Block wird nicht übernommen
    Wenn ich die Blöcke "Ungewählt" wähle, sichtbar waren "Unit 1"
    Dann "lena" hat die Blöcke "Brüche" gewählt

  Szenario: Das Abwählen behält den Lernstand der Karten
    Angenommen die Karte "house" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
    Wenn ich die Blöcke "" wähle, sichtbar waren "Unit 1"
    Dann "lena" hat die Blöcke "Brüche" gewählt
    Und die Karte "house" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig

  Szenario: Die Auswahl eines Kontos ändert nicht die eines anderen
    Wenn ich die Blöcke "" wähle, sichtbar waren "Brüche"
    Dann "tom" hat die Blöcke "Brüche" gewählt

  Szenario: Die Blockauswahl lässt sich auf die gewählten einschränken
    Dann die Blockauswahl nur mit gewählten zeigt "Brüche, Unit 1"

  Szenario: Ohne Parameter gilt die bevorzugte Jahrgangsstufe
    Angenommen es gibt die Jahrgangsstufe 7
    Und es gibt den Lernblock "Siebte" in der Jahrgangsstufe 7
    Und ich speichere im Profil die Jahrgangsstufe 7
    Dann die Blockauswahl ohne Parameter zeigt "Siebte"

  Szenario: Das Profil speichert Namen und Jahrgangsstufe
    Angenommen es gibt die Jahrgangsstufe 7
    Wenn ich im Profil den Namen "Lena" "Lernbär" und die Jahrgangsstufe 7 speichere
    Dann das Konto "lena" heißt "Lena" "Lernbär" mit der Jahrgangsstufe 7

  Szenariogrundriss: Eine unbekannte Jahrgangsstufe wird abgewiesen
    Wenn ich im Profil die Jahrgangsstufe "<wert>" speichere
    Dann das Profil meldet eine unbekannte Jahrgangsstufe

    Beispiele:
      | wert |
      | 999  |
      | abc  |
