# language: de
Funktionalität: Offene Seiten
  Offen sind nur die Anmeldeseite, ``/health/`` und die PWA-Hüllen (Manifest, Service Worker,
  drei Skripte). Alles andere verlangt eine Anmeldung.

  Szenario: Die Anmeldeseite ist offen
    Wenn ich "/login/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "csrfmiddlewaretoken"
    Und die Kopfzeile "set-cookie" enthält "csrftoken="

  Szenario: Der Health-Endpunkt braucht keine Anmeldung und liefert JSON
    Wenn ich "/health/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Kopfzeile "content-type" enthält "application/json"
    Und das Feld "status" ist "healthy"

  # Die Rust-Fassung zählt bis zum Umschalten 0.x, danach ab 2.0.0 (rust/docs/bauplan.md).
  @nur_django
  Szenario: Der Health-Endpunkt nennt die Versionsnummer der Django-Fassung
    Wenn ich "/health/" abrufe
    Dann das Feld "version" beginnt mit "1."

  Szenario: Der Health-Endpunkt nennt Zeitstempel und Datenbank
    Wenn ich "/health/" abrufe
    Dann das Feld "timestamp" beginnt mit "20"
    Und das Feld "checks.datenbank.status" ist "healthy"
    Und das Feld "checks.datenbank.details" ist "Verbindung erfolgreich"

  Szenario: Der Health-Endpunkt beschränkt die Methode nicht, verlangt aber das CSRF-Token
    Wenn ich "/health/" per POST aufrufe
    Dann antwortet der Dienst mit Status 403

  Szenario: Der Health-Endpunkt antwortet mit Token auch auf POST
    Wenn ich "/health/" per POST mit Token aufrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Das PWA-Manifest ist offen
    Wenn ich "/manifest.json" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Kopfzeile "content-type" enthält "application/manifest+json"

  Szenario: Der Service Worker ist offen
    Wenn ich "/sw.js" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Kopfzeile "content-type" enthält "application/javascript"

  Szenariogrundriss: Die Skripte der Offline-Nutzung sind offen
    Wenn ich "<pfad>" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Kopfzeile "content-type" enthält "application/javascript"

    Beispiele:
      | pfad                  |
      | /js/db.js             |
      | /js/sync.js           |
      | /js/offline-learning.js |

  Szenario: Eine unbekannte Adresse ist 404
    Wenn ich "/gibt-es-nicht/" abrufe
    Dann antwortet der Dienst mit Status 404

  Szenario: Die Startseite schickt Anonyme zur Anmeldung
    Wenn ich "/" abrufe
    Dann der Dienst leitet nach "/login/?next=/" weiter
