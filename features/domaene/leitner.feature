# language: de
Funktionalität: Leitner-Stufen und das Verbuchen von Antworten
  Fünf Stufen, Intervalle 1/2/4/7/14 Tage wie im Code (die Doku nannte früher 1/3/7/14/30).
  Richtig: eine Stufe weiter (höchstens 5), fällig nach dem Intervall der neuen Stufe. Falsch:
  zurück auf Stufe 1, sofort fällig. Der Lernstand gehört dem Konto, nicht dem Block.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
    Und ich bin "lena"

  Szenariogrundriss: Die Intervalle je Stufe
    Angenommen die Karte "Haus" steht für "lena" in Stufe <von> und ist in 0 Tagen fällig
    Wenn ich die Karte "Haus" richtig beantworte
    Dann die Karte "Haus" steht für "lena" in Stufe <nach> und ist in <tage> Tagen fällig

    Beispiele:
      | von | nach | tage |
      | 1   | 2    | 2    |
      | 2   | 3    | 4    |
      | 3   | 4    | 7    |
      | 4   | 5    | 14   |
      | 5   | 5    | 14   |

  Szenario: Eine falsche Antwort stellt die Karte auf Stufe 1 und sofort fällig
    Angenommen die Karte "Haus" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich die Karte "Haus" falsch beantworte
    Dann die Karte "Haus" steht für "lena" in Stufe 1 und ist in 0 Tagen fällig

  Szenario: Die erste Antwort legt den Lernstand an
    Wenn ich die Karte "Haus" richtig beantworte
    Dann die Karte "Haus" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig

  Szenario: Eine Antwort schreibt Lernergebnis, Tages- und Gesamtstatistik
    Wenn ich die Karte "Haus" richtig beantworte
    Dann "lena" hat 1 Antworten, davon 1 richtige
    Und die Tagesstatistik von "lena" im Lernblock "Vokabeln" zählt 1 gelernte, 1 richtige und 0 falsche
    Und die Serie von "lena" ist 1

  Szenario: Eine falsche Antwort zählt als gelernt, verlängert die Serie aber nicht
    Wenn ich die Karte "Haus" falsch beantworte
    Dann "lena" hat 1 Antworten, davon 0 richtige
    Und die Tagesstatistik von "lena" im Lernblock "Vokabeln" zählt 1 gelernte, 0 richtige und 1 falsche
    Und die Serie von "lena" ist 0

  Szenariogrundriss: Die Serie wächst nur von Tag zu Tag
    Angenommen "lena" hat zuletzt vor <tage> Tagen gelernt, Serie 3
    Wenn ich die Karte "Haus" richtig beantworte
    Dann die Serie von "lena" ist <serie>

    Beispiele:
      | tage | serie |
      | 0    | 3     |
      | 1    | 4     |
      | 2    | 1     |

  Szenario: Der Modus der Antwort wird ungeprüft gespeichert
    Wenn ich die Karte "Haus" richtig im Modus "zauber" beantworte
    Dann die letzte Antwort von "lena" hat den Modus "zauber"

  Szenario: Eine Antwort ändert nur den Lernstand des antwortenden Kontos
    Angenommen die Karte "Haus" steht für "tom" in Stufe 3 und ist in 4 Tagen fällig
    Wenn ich die Karte "Haus" falsch beantworte
    Dann die Karte "Haus" steht für "tom" in Stufe 3 und ist in 4 Tagen fällig

  Szenario: Eine unbekannte Karte gibt es nicht
    Wenn ich eine unbekannte Karte beantworte
    Dann gibt es die Karte nicht
