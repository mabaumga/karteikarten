# language: de
Funktionalität: Temporäre Kartenauswahl ("Subblock")
  Die Auswahl lebt in der Sitzung, je Lernblock, und verändert den Block nicht. Sie schränkt die
  Abfrage im Block ein (klassisch, rückwärts, Multiple Choice, Eintippen). Eine vollständige
  Auswahl gilt als keine Auswahl.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
      | Baum    | tree       |
      | Hund    | dog        |
    Und ich bin als "lena" angemeldet

  Szenario: Die Auswahlseite zeigt alle Karten nach Stufe gruppiert
    Wenn ich "/lernblock/{block:Vokabeln}/auswahl/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Haus"
    Und die Antwort enthält den Text "Baum"
    Und die Antwort enthält den Text "Hund"

  Szenario: Die Auswahlseite legt für jede Karte den Lernstand an
    Wenn ich "/lernblock/{block:Vokabeln}/auswahl/" abrufe
    Dann die Karte "Haus" steht für "lena" in Stufe 1

  Szenario: Eine Teilauswahl wird gespeichert und die Abfrage zeigt nur diese Karte
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert            |
      | karten | {karte:Baum}    |
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/" weiter
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann die Antwort enthält den Text "Baum"
    Und die Antwort enthält den Text "1 von 3"

  Szenario: Eine Teilauswahl gilt auch im Tippmodus
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert         |
      | karten | {karte:Hund} |
    Und ich "/lernblock/{block:Vokabeln}/lernen/tippen/" abrufe
    Dann die Antwort enthält den Text "Hund"

  Szenario: Eine Auswahl ohne Karte wird abgewiesen
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" ohne Eingaben sende
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Mindestens eine Karte"

  Szenario: Die vollständige Auswahl hebt die Auswahl auf
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert                                       |
      | karten | {karte:Haus} \| {karte:Baum} \| {karte:Hund} |
    Und ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann die Antwort enthält den Text "1 von 3" nicht

  Szenario: Die Auswahl aufheben stellt den ganzen Block wieder her
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert         |
      | karten | {karte:Baum} |
    Und ich "/lernblock/{block:Vokabeln}/auswahl/aufheben/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/lernblock/{block:Vokabeln}/" weiter

  Szenario: Nach dem Aufheben gilt die Auswahl nicht mehr
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert         |
      | karten | {karte:Baum} |
    Und ich "/lernblock/{block:Vokabeln}/auswahl/aufheben/" per POST mit Token aufrufe
    Und ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann die Antwort enthält den Text "3 &uuml;brig"

  Szenario: Karten fremder Blöcke fließen nicht in die Auswahl
    Angenommen es gibt den Lernblock "Anderer"
    Und der Lernblock "Anderer" enthält die Karten:
      | Begriff | Definition |
      | Fremd   | foreign    |
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert                       |
      | karten | {karte:Fremd}              |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Mindestens eine Karte"

  Szenario: Das Zurücksetzen betrifft bei aktiver Auswahl nur die gewählten Karten
    Angenommen die Karte "Haus" steht für "lena" in Stufe 3 und ist in 5 Tagen fällig
    Und die Karte "Baum" steht für "lena" in Stufe 3 und ist in 5 Tagen fällig
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert         |
      | karten | {karte:Baum} |
    Und ich "/lernblock/{block:Vokabeln}/lernen/zuruecksetzen/" per POST mit Token aufrufe
    Dann die Karte "Baum" steht für "lena" in Stufe 3 und ist in 0 Tagen fällig
    Und die Karte "Haus" steht für "lena" in Stufe 3 und ist in 5 Tagen fällig

  Szenario: Die Auswahl eines Kontos gilt nicht für ein anderes
    Angenommen es gibt das Konto "tom"
    Wenn ich an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert         |
      | karten | {karte:Baum} |
    Und ich "/logout/" per POST mit Token aufrufe
    Und ich bin als "tom" angemeldet
    Und ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann die Antwort enthält den Text "3 &uuml;brig"

  Szenario: Die Vorauswahl nur=problem markiert Karten mit falschen Antworten
    Wenn ich an "/api/karte/{karte:Hund}/antwort/" sende:
      | Feld    | Wert  |
      | richtig | false |
    Und ich "/lernblock/{block:Vokabeln}/auswahl/?nur=problem" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Die Auswahl ohne CSRF-Token wird abgewiesen
    Wenn ich ohne CSRF-Token an "/lernblock/{block:Vokabeln}/auswahl/" sende:
      | Feld   | Wert         |
      | karten | {karte:Baum} |
    Dann antwortet der Dienst mit Status 403
