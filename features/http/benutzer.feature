# language: de
Funktionalität: Benutzerverwaltung und Sicherung (nur Mitarbeiter)
  Mitarbeiter legen Konten an (mit Pflicht zum Kennwortwechsel), bearbeiten und löschen sie und
  erstellen Sicherungen als JSON-Dateien. Das eigene Konto lässt sich nicht löschen.

  Grundlage:
    Angenommen es gibt das Konto "chef" als Mitarbeiter
    Und es gibt das Konto "lena"
    Und ich bin als Mitarbeiter "chef" angemeldet

  Szenario: Die Liste zeigt alle Konten
    Wenn ich "/admin-benutzer/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "lena"
    Und die Antwort enthält den Text "chef"

  Szenario: Ein Konto wird angelegt und muss das Kennwort ändern
    Wenn ich an "/admin-benutzer/neu/" sende:
      | Feld       | Wert         |
      | username   | tom          |
      | first_name | Tom          |
      | password   | start-1234   |
    Dann der Dienst leitet nach "/admin-benutzer/" weiter
    Und es gibt 3 Konten
    Und das Konto "tom" muss das Kennwort ändern
    Und das Konto "tom" ist kein Mitarbeiter
    Und das Kennwort des Kontos "tom" ist in der Datenbank als "pbkdf2_sha256" gespeichert

  Szenario: Ein Konto kann als Mitarbeiter angelegt werden
    Wenn ich an "/admin-benutzer/neu/" sende:
      | Feld     | Wert       |
      | username | tina       |
      | password | start-1234 |
      | is_staff | on         |
    Dann das Konto "tina" ist Mitarbeiter

  Szenario: Ein vorhandener Benutzername wird abgewiesen
    Wenn ich an "/admin-benutzer/neu/" sende:
      | Feld     | Wert       |
      | username | lena       |
      | password | start-1234 |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "existiert bereits"
    Und es gibt 2 Konten

  Szenario: Ein Konto ohne Namen und ohne Kennwort wird abgewiesen
    Wenn ich an "/admin-benutzer/neu/" ohne Eingaben sende
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Benutzername ist erforderlich"
    Und die Antwort enthält den Text "Passwort ist erforderlich"

  Szenario: Ein zu kurzes Kennwort wird abgewiesen
    Wenn ich an "/admin-benutzer/neu/" sende:
      | Feld     | Wert |
      | username | tom  |
      | password | abc  |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "mindestens 6 Zeichen"
    Und es gibt 2 Konten

  Szenario: Ein Konto wird bearbeitet
    Wenn ich an "/admin-benutzer/{konto:lena}/bearbeiten/" sende:
      | Feld       | Wert    |
      | first_name | Lena    |
      | last_name  | Lernbär |
      | is_staff   | on      |
      | is_active  | on      |
    Dann der Dienst leitet nach "/admin-benutzer/" weiter
    Und das Konto "lena" ist Mitarbeiter
    Und das Konto "lena" heißt "Lena" "Lernbär"

  Szenario: Ein nicht angekreuztes Aktiv-Feld sperrt das Konto
    Wenn ich an "/admin-benutzer/{konto:lena}/bearbeiten/" sende:
      | Feld       | Wert |
      | first_name | Lena |
    Dann das Konto "lena" ist gesperrt

  Szenario: Ein neues Kennwort setzt die Pflicht zum Wechsel
    Wenn ich an "/admin-benutzer/{konto:lena}/bearbeiten/" sende:
      | Feld           | Wert       |
      | is_active      | on         |
      | reset_password | neu-123456 |
    Dann der Dienst leitet nach "/admin-benutzer/" weiter
    Und das Konto "lena" muss das Kennwort ändern

  Szenario: Ein zu kurzes neues Kennwort wird abgewiesen
    Wenn ich an "/admin-benutzer/{konto:lena}/bearbeiten/" sende:
      | Feld           | Wert |
      | is_active      | on   |
      | reset_password | abc  |
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "mindestens 6 Zeichen"
    Und das Konto "lena" muss das Kennwort nicht ändern

  Szenario: Ein anderes Konto wird gelöscht
    Wenn ich "/admin-benutzer/{konto:lena}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/admin-benutzer/" weiter
    Und es gibt 1 Konten

  Szenario: Das eigene Konto lässt sich nicht löschen
    Wenn ich "/admin-benutzer/{konto:chef}/loeschen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/admin-benutzer/" weiter
    Und es gibt 2 Konten

  Szenario: Das Löschen eines Kontos löscht dessen Tests und Lernstand
    Angenommen es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
    Und die Karte "Haus" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und es gibt den Test "Klausur" von "lena" mit den Karten "Haus"
    Wenn ich "/admin-benutzer/{konto:lena}/loeschen/" per POST mit Token aufrufe
    Dann es gibt 0 Tests
    Und es gibt 1 Karten

  Szenario: Das Anlegen ohne CSRF-Token wird abgewiesen
    Wenn ich ohne CSRF-Token an "/admin-benutzer/neu/" sende:
      | Feld     | Wert       |
      | username | tom        |
      | password | start-1234 |
    Dann antwortet der Dienst mit Status 403
    Und es gibt 2 Konten

  # --- Sicherung --------------------------------------------------------------------------

  Szenario: Die Sicherungsseite ist ohne Sicherungen leer
    Wenn ich "/admin-backup/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Eine Sicherung in Einzeldateien wird erstellt
    Angenommen es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
    Wenn ich "/admin-backup/erstellen/" per POST mit Token aufrufe
    Dann der Dienst leitet nach "/admin-backup/" weiter

  Szenario: Eine Sicherung in einer Datei wird erstellt und angeboten
    Wenn ich an "/admin-backup/erstellen/" sende:
      | Feld  | Wert   |
      | modus | single |
    Und ich "/admin-backup/" abrufe
    Dann die Antwort enthält den Text "/admin-backup/download/"

  Szenario: Eine Sicherung lässt sich herunterladen
    Wenn ich an "/admin-backup/erstellen/" sende:
      | Feld  | Wert   |
      | modus | single |
    Und ich die erste Sicherung herunterlade
    Dann antwortet der Dienst mit Status 200
    Und die Kopfzeile "content-disposition" enthält "attachment"

  Szenario: Eine unbekannte Sicherung führt zurück zur Liste
    Wenn ich "/admin-backup/download/gibt-es-nicht.json/" abrufe
    Dann der Dienst leitet nach "/admin-backup/" weiter

  Szenario: Ein Pfad aus dem Sicherungsordner hinaus wird nicht ausgeliefert
    Wenn ich "/admin-backup/download/%2E%2E%2Fdb.sqlite3/" abrufe
    Dann antwortet der Dienst mit Status 404
