# language: de
Funktionalität: Rollen und Zugriff je Route
  Rollen: anonym, Lernender (angemeldet, ohne ``is_staff``) und Mitarbeiter (``is_staff``).
  Anonyme werden auf ``/login/?next=<Pfad>`` geschickt (302). Verwaltungsrouten schicken einen
  angemeldeten Lernenden ohne Fehlerseite auf ``/`` zurück (302, nie 403). Ein Objekt, das es
  nicht gibt, ist 404. Alle POST brauchen das CSRF-Token (sonst 403).

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "chef" als Mitarbeiter
    Und es gibt den Lernblock "Mathe"
    Und der Lernblock "Mathe" enthält die Karten:
      | Begriff | Definition |
      | eins    | one        |
      | zwei    | two        |
      | drei    | three      |
      | vier    | four       |
    Und es gibt das Buch "Green Line"
    Und das Buch "Green Line" hat das Kapitel "Unit 1"
    Und es gibt den Test "Klausur" von "lena" mit den Karten "eins, zwei"

  Szenariogrundriss: Anonyme werden bei Seiten für Angemeldete auf die Anmeldeseite geschickt
    Wenn ich "<pfad>" abrufe
    Dann die Weiterleitung beginnt mit "/login/?next=<pfad>"

    Beispiele:
      | pfad                                    |
      | /                                       |
      | /fortschritt/                           |
      | /mehr/                                  |
      | /profil/                                |
      | /meine-lernbloecke/                     |
      | /tests/                                 |
      | /tests/neu/                             |
      | /tests/{test:Klausur}/                  |
      | /tests/{test:Klausur}/bearbeiten/       |
      | /tests/{test:Klausur}/lernen/           |
      | /tests/{test:Klausur}/lernen/klassisch/ |
      | /tests/{test:Klausur}/fortschritt/      |
      | /lernblock/{block:Mathe}/               |
      | /lernblock/{block:Mathe}/fortschritt/   |
      | /lernblock/{block:Mathe}/modus/         |
      | /lernblock/{block:Mathe}/auswahl/       |
      | /lernblock/{block:Mathe}/lernen/        |
      | /lernblock/{block:Mathe}/lernen/klassisch/ |
      | /lernblock/{block:Mathe}/lernen/rueckwaerts/ |
      | /lernblock/{block:Mathe}/lernen/multiple-choice/ |
      | /lernblock/{block:Mathe}/lernen/tippen/ |
      | /lernen/alles/                          |
      | /lernen/kombiniert/auswahl/             |
      | /lernen/kombiniert/                     |
      | /lernen/kombiniert/multiple-choice/     |
      | /lernen/kombiniert/tippen/              |
      | /lernen/offline/                        |
      | /api/sync/pull/                         |
      | /passwort-aendern/                      |

  Szenariogrundriss: Anonyme werden bei Verwaltungsseiten auf die Anmeldeseite geschickt
    Wenn ich "<pfad>" abrufe
    Dann die Weiterleitung beginnt mit "/login/?next=<pfad>"

    Beispiele:
      | pfad                                      |
      | /buecher/                                 |
      | /buecher/neu/                             |
      | /buecher/{buch:Green Line}/               |
      | /buecher/{buch:Green Line}/bearbeiten/    |
      | /buecher/{buch:Green Line}/kapitel/neu/   |
      | /kapitel/{kapitel:Unit 1}/bearbeiten/     |
      | /lernblock/neu/                           |
      | /lernblock/{block:Mathe}/bearbeiten/      |
      | /lernblock/{block:Mathe}/karten/          |
      | /lernblock/{block:Mathe}/karten/neu/      |
      | /lernblock/{block:Mathe}/karten/import/   |
      | /karte/{karte:eins}/bearbeiten/           |
      | /admin-benutzer/                          |
      | /admin-benutzer/neu/                      |
      | /admin-benutzer/{konto:lena}/bearbeiten/  |
      | /admin-backup/                            |

  Szenariogrundriss: Anonyme werden bei Aktionen per POST auf die Anmeldeseite geschickt
    Wenn ich "<pfad>" per POST mit Token aufrufe
    Dann die Weiterleitung beginnt mit "/login/?next=<pfad>"

    Beispiele:
      | pfad                                        |
      | /meine-lernbloecke/speichern/               |
      | /tests/{test:Klausur}/loeschen/             |
      | /tests/{test:Klausur}/zuruecksetzen/        |
      | /tests/{test:Klausur}/karte/{karte:eins}/entfernen/ |
      | /lernblock/{block:Mathe}/in-test/           |
      | /lernblock/{block:Mathe}/auswahl/aufheben/  |
      | /lernblock/{block:Mathe}/lernen/zuruecksetzen/ |
      | /lernen/kombiniert/zuruecksetzen/           |
      | /api/karte/{karte:eins}/antwort/            |
      | /api/karte/{karte:eins}/tippen/             |
      | /api/sync/push/                             |
      | /lernblock/{block:Mathe}/loeschen/          |
      | /karte/{karte:eins}/loeschen/               |
      | /buecher/{buch:Green Line}/loeschen/        |
      | /kapitel/{kapitel:Unit 1}/loeschen/         |
      | /admin-benutzer/{konto:lena}/loeschen/      |
      | /admin-backup/erstellen/                    |

  Szenario: Der Backup-Download braucht eine Anmeldung
    Wenn ich "/admin-backup/download/x.json/" abrufe
    Dann die Weiterleitung beginnt mit "/login/?next=/admin-backup/download/x.json/"

  Szenariogrundriss: Ein Lernender sieht die Seiten für Angemeldete
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status <status>

    Beispiele:
      | pfad                                          | status |
      | /                                             | 200    |
      | /fortschritt/                                 | 200    |
      | /mehr/                                        | 200    |
      | /profil/                                      | 200    |
      | /meine-lernbloecke/                           | 200    |
      | /tests/                                       | 200    |
      | /tests/neu/                                   | 200    |
      | /tests/{test:Klausur}/                        | 200    |
      | /tests/{test:Klausur}/bearbeiten/             | 200    |
      | /tests/{test:Klausur}/fortschritt/            | 200    |
      | /lernblock/{block:Mathe}/                     | 200    |
      | /lernblock/{block:Mathe}/fortschritt/         | 200    |
      | /lernblock/{block:Mathe}/modus/               | 200    |
      | /lernblock/{block:Mathe}/auswahl/             | 200    |
      | /lernblock/{block:Mathe}/lernen/klassisch/    | 200    |
      | /lernblock/{block:Mathe}/lernen/multiple-choice/ | 200 |
      | /lernblock/{block:Mathe}/lernen/tippen/       | 200    |
      | /lernen/kombiniert/auswahl/                   | 200    |
      | /lernen/offline/                              | 200    |
      | /api/sync/pull/                               | 200    |
      | /passwort-aendern/                            | 200    |
      | /lernblock/999999/                            | 404    |
      | /lernblock/999999/lernen/klassisch/           | 404    |
      | /lernblock/999999/fortschritt/                | 404    |
      | /lernblock/999999/auswahl/                    | 404    |
      | /lernblock/999999/modus/                      | 404    |
      | /lernblock/999999/lernen/                     | 404    |
      | /lernblock/999999/lernen/tippen/              | 404    |
      | /tests/999999/                                | 404    |
      | /tests/999999/lernen/                         | 404    |
      | /tests/999999/bearbeiten/                     | 404    |
      | /tests/999999/fortschritt/                    | 404    |

  Szenariogrundriss: Ein Lernender wird von Verwaltungsseiten auf die Startseite zurückgeschickt
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann der Dienst leitet nach "/" weiter

    Beispiele:
      | pfad                                      |
      | /buecher/                                 |
      | /buecher/neu/                             |
      | /buecher/{buch:Green Line}/               |
      | /buecher/{buch:Green Line}/bearbeiten/    |
      | /buecher/{buch:Green Line}/kapitel/neu/   |
      | /kapitel/{kapitel:Unit 1}/bearbeiten/     |
      | /lernblock/neu/                           |
      | /lernblock/{block:Mathe}/bearbeiten/      |
      | /lernblock/{block:Mathe}/karten/          |
      | /lernblock/{block:Mathe}/karten/neu/      |
      | /lernblock/{block:Mathe}/karten/import/   |
      | /karte/{karte:eins}/bearbeiten/           |
      | /admin-benutzer/                          |
      | /admin-benutzer/neu/                      |
      | /admin-benutzer/{konto:chef}/bearbeiten/  |
      | /admin-backup/                            |
      | /admin-backup/download/x.json/            |
      | /lernblock/999999/karten/                 |
      | /buecher/999999/                          |

  Szenariogrundriss: Ein Lernender kann Verwaltungsaktionen per POST nicht auslösen
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "<pfad>" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/" weiter

    Beispiele:
      | pfad                                   |
      | /lernblock/{block:Mathe}/loeschen/     |
      | /karte/{karte:eins}/loeschen/          |
      | /buecher/{buch:Green Line}/loeschen/   |
      | /kapitel/{kapitel:Unit 1}/loeschen/    |
      | /admin-benutzer/{konto:chef}/loeschen/ |
      | /admin-backup/erstellen/               |

  Szenario: Die Verwaltungsaktionen eines Lernenden lassen die Daten unverändert
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "/lernblock/{block:Mathe}/loeschen/" per POST mit Token aufrufe
    Und ich "/karte/{karte:eins}/loeschen/" per POST mit Token aufrufe
    Und ich "/admin-benutzer/{konto:chef}/loeschen/" per POST mit Token aufrufe
    Dann es gibt 1 Lernblöcke
    Und es gibt 4 Karten
    Und es gibt 2 Konten

  Szenariogrundriss: Ein Mitarbeiter sieht die Verwaltungsseiten
    Angenommen ich bin als Mitarbeiter "chef" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status <status>

    Beispiele:
      | pfad                                      | status |
      | /buecher/                                 | 200    |
      | /buecher/neu/                             | 200    |
      | /buecher/{buch:Green Line}/               | 200    |
      | /buecher/{buch:Green Line}/bearbeiten/    | 200    |
      | /buecher/{buch:Green Line}/kapitel/neu/   | 200    |
      | /kapitel/{kapitel:Unit 1}/bearbeiten/     | 200    |
      | /lernblock/neu/                           | 200    |
      | /lernblock/{block:Mathe}/bearbeiten/      | 200    |
      | /lernblock/{block:Mathe}/karten/          | 200    |
      | /lernblock/{block:Mathe}/karten/neu/      | 200    |
      | /lernblock/{block:Mathe}/karten/import/   | 200    |
      | /karte/{karte:eins}/bearbeiten/           | 200    |
      | /admin-benutzer/                          | 200    |
      | /admin-benutzer/neu/                      | 200    |
      | /admin-benutzer/{konto:lena}/bearbeiten/  | 200    |
      | /admin-backup/                            | 200    |
      | /buecher/999999/                          | 404    |
      | /buecher/999999/bearbeiten/               | 404    |
      | /kapitel/999999/bearbeiten/               | 404    |
      | /lernblock/999999/bearbeiten/             | 404    |
      | /lernblock/999999/karten/                 | 404    |
      | /lernblock/999999/karten/neu/             | 404    |
      | /lernblock/999999/karten/import/          | 404    |
      | /karte/999999/bearbeiten/                 | 404    |
      | /admin-benutzer/999999/bearbeiten/        | 404    |
      | /admin-backup/download/gibt-es-nicht.json/ | 302   |

  Szenariogrundriss: Die Löschaktionen nehmen nur POST an
    Angenommen ich bin als Mitarbeiter "chef" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status 405

    Beispiele:
      | pfad                                   |
      | /lernblock/{block:Mathe}/loeschen/     |
      | /karte/{karte:eins}/loeschen/          |
      | /buecher/{buch:Green Line}/loeschen/   |
      | /kapitel/{kapitel:Unit 1}/loeschen/    |
      | /admin-benutzer/{konto:lena}/loeschen/ |
      | /admin-backup/erstellen/               |

  Szenariogrundriss: Die Aktionen der Lernenden nehmen nur POST an
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status 405

    Beispiele:
      | pfad                                        |
      | /meine-lernbloecke/speichern/               |
      | /tests/{test:Klausur}/loeschen/             |
      | /tests/{test:Klausur}/zuruecksetzen/        |
      | /tests/{test:Klausur}/karte/{karte:eins}/entfernen/ |
      | /lernblock/{block:Mathe}/in-test/           |
      | /lernblock/{block:Mathe}/auswahl/aufheben/  |
      | /lernblock/{block:Mathe}/lernen/zuruecksetzen/ |
      | /lernen/kombiniert/zuruecksetzen/           |
      | /api/karte/{karte:eins}/antwort/            |
      | /api/karte/{karte:eins}/tippen/             |
      | /api/sync/push/                             |

  Szenariogrundriss: Ein Objekt, das es nicht gibt, ist bei POST-Aktionen 404
    Angenommen ich bin als Mitarbeiter "chef" angemeldet
    Wenn ich "<pfad>" per POST mit Token aufrufe
    Dann antwortet der Dienst mit Status 404

    Beispiele:
      | pfad                              |
      | /lernblock/999999/loeschen/       |
      | /karte/999999/loeschen/           |
      | /buecher/999999/loeschen/         |
      | /kapitel/999999/loeschen/         |
      | /admin-benutzer/999999/loeschen/  |
      | /api/karte/999999/antwort/        |
      | /api/karte/999999/tippen/         |
      | /lernblock/999999/auswahl/aufheben/ |
      | /lernblock/999999/lernen/zuruecksetzen/ |
      | /lernblock/999999/in-test/        |
