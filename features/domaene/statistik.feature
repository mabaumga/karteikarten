# language: de
Funktionalität: Fortschritt und Startseite
  Die Erstversuchsquote zählt die erste Antwort je Karte. Prozente runden wie Python (bei genau
  ,5 zur geraden Zahl). Die Startseite zeigt nur die gewählten Blöcke; die heutigen Antworten
  zählen bei aktivem Schulfach-Filter nur in den gezeigten Blöcken.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt das Schulfach "Englisch"
    Und es gibt das Schulfach "Mathe"
    Und es gibt den Lernblock "Unit 1" im Schulfach "Englisch"
    Und es gibt den Lernblock "Brüche" im Schulfach "Mathe"
    Und der Lernblock "Unit 1" enthält die Karten:
      | Begriff | Definition |
      | house   | Haus       |
      | tree    | Baum       |
    Und der Lernblock "Brüche" enthält die Karten:
      | Begriff | Definition |
      | Zähler  | oben       |
    Und das Konto "lena" hat den Lernblock "Unit 1" gewählt
    Und das Konto "lena" hat den Lernblock "Brüche" gewählt
    Und ich bin "lena"

  Szenario: Die Erstversuchsquote zählt nur die erste Antwort je Karte
    Wenn ich die Karte "house" falsch beantworte
    Und ich die Karte "house" richtig beantworte
    Und ich die Karte "tree" richtig beantworte
    Dann der Fortschritt des Lernblocks "Unit 1" hat die Erstversuchsquote 50 bei 1 von 2
    Und der Fortschritt des Lernblocks "Unit 1" nennt die Problemkarten "house"

  Szenario: Nie geübt hängt an den Antworten, nicht am Lernstand
    Angenommen die Karte "house" steht für "lena" in Stufe 5 und ist in 3 Tagen fällig
    Dann der Fortschritt des Lernblocks "Unit 1" zählt 0 sitzen, 0 in Arbeit, 2 nie geübt, 1 fällig

  Szenario: Die Startseite zeigt die gewählten Blöcke mit ihrem Zustand
    Angenommen die Karte "Zähler" steht für "lena" in Stufe 3 und ist in 3 Tagen fällig
    Wenn ich die Startseite öffne
    Dann die Startseite zeigt "Unit 1" mit "Heute üben" und "Brüche" mit "In 3 Tagen fällig"
    Und die Startseite zählt 3 Karten, davon 2 fällig

  Szenario: Morgen fällig heißt heute geschafft
    Angenommen die Karte "Zähler" steht für "lena" in Stufe 2 und ist in 1 Tagen fällig
    Wenn ich die Startseite öffne
    Dann die Startseite zeigt "Brüche" mit "Heute geschafft"

  Szenario: Der Schulfach-Filter blendet andere Fächer aus und zählt nur deren Antworten
    Angenommen ich die Karte "house" richtig beantworte
    Und ich die Karte "Zähler" falsch beantworte
    Wenn ich die Startseite mit dem Schulfach "Englisch" öffne
    Dann die Startseite zeigt die Blöcke "Unit 1"
    Und heute sind 1 richtig und 0 falsch
    Wenn ich die Startseite öffne
    Dann heute sind 1 richtig und 1 falsch

  Szenario: Antworten von gestern zählen heute nicht
    Angenommen ich die Karte "house" richtig beantworte
    Und es ist der nächste Tag
    Wenn ich die Startseite öffne
    Dann heute sind 0 richtig und 0 falsch

  Szenario: Der Fortschritt gliedert nach Schulfach
    Dann der Fortschritt gliedert in "Englisch, Mathe"

  Szenario: Der Fortschritt zählt nur die eigenen Antworten
    Angenommen ich bin "tom"
    Und ich die Karte "house" falsch beantworte
    Und ich bin "lena"
    Dann der Fortschritt des Lernblocks "Unit 1" hat die Erstversuchsquote 0 bei 0 von 0
