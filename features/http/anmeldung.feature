# language: de
Funktionalität: Anmeldung, Abmeldung und Kennwortwechsel
  Die Anmeldung ist die von Django (``/login/``, Formularfelder ``username`` und ``password``).
  Abmelden geht nur per POST. Ein Konto mit Pflicht zum Kennwortwechsel kommt auf keine andere
  Seite als auf den Wechsel, die Abmeldung, die Anmeldeseite und die beiden PWA-Hüllen.

  Szenario: Die Anmeldung mit richtigen Daten führt auf die Startseite
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert       |
      | username | lena       |
      | password | {kennwort} |
    Dann der Dienst leitet nach "/" weiter
    Und die Kopfzeile "set-cookie" enthält "sessionid="

  Szenario: Nach der Anmeldung steht die Startseite offen
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert       |
      | username | lena       |
      | password | {kennwort} |
    Und ich "/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Ein falsches Kennwort bleibt auf der Anmeldeseite
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert        |
      | username | lena        |
      | password | falsch-1234 |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "alert"
    Und die Kopfzeile "set-cookie" enthält "csrftoken="

  Szenario: Ein falsches Kennwort legt keine Sitzung an
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert        |
      | username | lena        |
      | password | falsch-1234 |
    Und ich "/" abrufe
    Dann der Dienst leitet nach "/login/?next=/" weiter

  Szenario: Ein unbekanntes Konto kommt nicht hinein
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert       |
      | username | niemand    |
      | password | {kennwort} |
    Dann antwortet der Dienst mit Status 200

  Szenario: Ein gesperrtes Konto kommt nicht hinein
    Angenommen es gibt das gesperrte Konto "gesperrt"
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert       |
      | username | gesperrt   |
      | password | {kennwort} |
    Dann antwortet der Dienst mit Status 200

  Szenario: Die Anmeldung gibt den Zielpfad aus ``next`` weiter
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/?next=/mehr/" das Formular an "/login/?next=/mehr/" absende:
      | Feld     | Wert       |
      | username | lena       |
      | password | {kennwort} |
    Dann der Dienst leitet nach "/mehr/" weiter

  Szenario: Ein fremdes Ziel in ``next`` wird nicht befolgt
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/" das Formular an "/login/?next=https://fremd.example/" absende:
      | Feld     | Wert       |
      | username | lena       |
      | password | {kennwort} |
    Dann der Dienst leitet nach "/" weiter

  Szenario: Ein Angemeldeter sieht die Anmeldeseite trotzdem
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "/login/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Das Kennwort ist als PBKDF2 gespeichert
    Angenommen es gibt das Konto "lena"
    Dann das Kennwort des Kontos "lena" ist in der Datenbank als "pbkdf2_sha256" gespeichert

  Szenario: Abmelden geht nicht per GET
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "/logout/" abrufe
    Dann antwortet der Dienst mit Status 405

  Szenario: Abmelden per POST führt auf die Anmeldeseite und beendet die Sitzung
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "/logout/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/login/" weiter

  Szenario: Nach dem Abmelden steht die Startseite nicht mehr offen
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "/logout/" per POST mit Token aufrufe
    Und ich "/" abrufe
    Dann der Dienst leitet nach "/login/?next=/" weiter

  Szenario: Abmelden ohne CSRF-Token wird abgewiesen
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "/logout/" per POST aufrufe
    Dann antwortet der Dienst mit Status 403

  Szenario: Die Anmeldung ohne CSRF-Token wird abgewiesen
    Angenommen es gibt das Konto "lena"
    Wenn ich ohne CSRF-Token an "/login/" sende:
      | Feld     | Wert       |
      | username | lena       |
      | password | {kennwort} |
    Dann antwortet der Dienst mit Status 403

  # Befund KK-20: Die Pflicht zum Kennwortwechsel greift heute nie (Weiche sieht resolver_match nicht).
  @befund
  Szenario: Ein Konto mit Pflicht zum Wechsel kommt von der Startseite zum Wechsel
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich "/" abrufe
    Dann der Dienst leitet nach "/passwort-aendern/" weiter

  # Befund KK-20: Die Pflicht zum Kennwortwechsel greift heute nie (Weiche sieht resolver_match nicht).
  @befund
  Szenariogrundriss: Mit Pflicht zum Wechsel sind alle Seiten außer den erlaubten gesperrt
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann der Dienst leitet nach "/passwort-aendern/" weiter

    Beispiele:
      | pfad                      |
      | /mehr/                    |
      | /fortschritt/             |
      | /profil/                  |
      | /tests/                   |
      | /meine-lernbloecke/       |
      | /api/sync/pull/           |
      | /lernen/offline/          |
      | /js/db.js                 |
      | /js/sync.js               |
      | /health/                  |

  Szenariogrundriss: Mit Pflicht zum Wechsel bleiben diese Seiten offen
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status 200

    Beispiele:
      | pfad               |
      | /passwort-aendern/ |
      | /login/            |
      | /manifest.json     |
      | /sw.js             |

  Szenario: Mit Pflicht zum Wechsel ist die Abmeldung erlaubt
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich "/logout/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/login/" weiter

  # Befund KK-20: Die Pflicht zum Kennwortwechsel greift heute nie (Weiche sieht resolver_match nicht).
  @befund
  Szenario: Die Anmeldung eines neuen Kontos landet beim Wechsel
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert       |
      | username | neu        |
      | password | {kennwort} |
    Und ich "/" abrufe
    Dann der Dienst leitet nach "/passwort-aendern/" weiter

  Szenario: Der Kennwortwechsel zeigt bei Pflicht den Hinweis
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich "/passwort-aendern/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Der Kennwortwechsel gelingt und hebt die Pflicht auf
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert            |
      | current_password | {kennwort}      |
      | new_password     | neues-kennwort1 |
      | confirm_password | neues-kennwort1 |
    Dann der Dienst leitet nach "/" weiter
    Und das Konto "neu" muss das Kennwort nicht ändern

  Szenario: Nach dem Wechsel bleibt die Sitzung bestehen
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert            |
      | current_password | {kennwort}      |
      | new_password     | neues-kennwort1 |
      | confirm_password | neues-kennwort1 |
    Und ich "/mehr/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Nach dem Wechsel gilt das neue Kennwort
    Angenommen es gibt das Konto "neu"
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert            |
      | current_password | {kennwort}      |
      | new_password     | neues-kennwort1 |
      | confirm_password | neues-kennwort1 |
    Und ich "/logout/" per POST mit Token aufrufe
    Und ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert            |
      | username | neu             |
      | password | neues-kennwort1 |
    Dann der Dienst leitet nach "/" weiter

  Szenario: Nach dem Wechsel gilt das alte Kennwort nicht mehr
    Angenommen es gibt das Konto "neu"
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert            |
      | current_password | {kennwort}      |
      | new_password     | neues-kennwort1 |
      | confirm_password | neues-kennwort1 |
    Und ich "/logout/" per POST mit Token aufrufe
    Und ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert       |
      | username | neu        |
      | password | {kennwort} |
    Dann antwortet der Dienst mit Status 200

  Szenario: Ein falsches aktuelles Kennwort verhindert den Wechsel
    Angenommen es gibt das Konto "neu" mit Pflicht zum Kennwortwechsel
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert            |
      | current_password | falsch-1234     |
      | new_password     | neues-kennwort1 |
      | confirm_password | neues-kennwort1 |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Aktuelles Passwort ist falsch."
    Und das Konto "neu" muss das Kennwort ändern

  Szenario: Ein zu kurzes neues Kennwort wird abgewiesen
    Angenommen es gibt das Konto "neu"
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert       |
      | current_password | {kennwort} |
      | new_password     | abc        |
      | confirm_password | abc        |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "mindestens 6 Zeichen"

  Szenario: Eine abweichende Bestätigung wird abgewiesen
    Angenommen es gibt das Konto "neu"
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert            |
      | current_password | {kennwort}      |
      | new_password     | neues-kennwort1 |
      | confirm_password | anderes-kennwort |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "stimmen nicht ueberein"

  Szenario: Das neue Kennwort muss sich vom aktuellen unterscheiden
    Angenommen es gibt das Konto "neu"
    Und ich bin als "neu" angemeldet
    Wenn ich auf "/passwort-aendern/" das Formular an "/passwort-aendern/" absende:
      | Feld             | Wert       |
      | current_password | {kennwort} |
      | new_password     | {kennwort} |
      | confirm_password | {kennwort} |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "unterscheiden"

  Szenario: Der Kennwortwechsel braucht eine Anmeldung
    Wenn ich "/passwort-aendern/" abrufe
    Dann der Dienst leitet nach "/login/?next=/passwort-aendern/" weiter

  Szenario: Der Kennwortwechsel ohne CSRF-Token wird abgewiesen
    Angenommen ich bin als "neu" angemeldet
    Wenn ich ohne CSRF-Token an "/passwort-aendern/" sende:
      | Feld             | Wert            |
      | current_password | {kennwort}      |
      | new_password     | neues-kennwort1 |
      | confirm_password | neues-kennwort1 |
    Dann antwortet der Dienst mit Status 403
