# language: de
Funktionalität: Was die Doku nennt und der Dienst nicht kennt
  ``docs/FACHLICHE_BESCHREIBUNG.md`` (Abschnitt 7) führt Adressen auf, die es im Code nicht gibt.
  Django gilt: Die Szenarien halten fest, was der Dienst heute tut; die Abweichungen stehen in
  ``docs/http-szenarien.md`` (Widerspruchsliste) und in KK-19.

  Szenariogrundriss: Eine in der Doku genannte Adresse gibt es nicht
    Angenommen es gibt das Konto "chef" als Mitarbeiter
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
    Und ich bin als Mitarbeiter "chef" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status 404

    Beispiele:
      | pfad                  |
      | /lernblock/           |
      | /karte/{karte:Haus}/  |
      | /statistik/           |

  Szenariogrundriss: Eine Adresse ohne Schrägstrich am Ende wird mit 301 ergänzt
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status 301
    Und die Kopfzeile "location" ist "<ziel>"

    Beispiele:
      | pfad   | ziel    |
      | /login | /login/ |
      | /mehr  | /mehr/  |
