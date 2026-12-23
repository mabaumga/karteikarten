# language: de
Funktionalität: Offline-Abgleich (api/sync/pull und api/sync/push)
  Die Schnittstelle bedient nur die eigene PWA. Anonyme werden wie bei jeder Seite auf die
  Anmeldeseite umgeleitet (302, kein 401). Fehler im Rumpf sind JSON mit ``error``.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt den Lernblock "Gewählt"
    Und es gibt den Lernblock "Anderer"
    Und der Lernblock "Gewählt" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
      | Baum    | tree       |
    Und der Lernblock "Anderer" enthält die Karten:
      | Begriff | Definition |
      | Hund    | dog        |
    Und das Konto "lena" hat den Lernblock "Gewählt" gewählt
    Und ich bin als "lena" angemeldet

  Szenario: Der Abruf ohne Angabe liefert die gewählten Blöcke mit Karten
    Wenn ich "/api/sync/pull/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Kopfzeile "content-type" enthält "application/json"
    Und das Feld "lernbloecke" hat 1 Einträge
    Und das Feld "lernbloecke.0.name" ist "Gewählt"
    Und das Feld "karten" hat 2 Einträge
    Und das Feld "timestamp" beginnt mit "20"

  Szenario: Die Karten tragen die Felder für die Offline-Nutzung
    Wenn ich "/api/sync/pull/" abrufe
    Dann das Feld "karten.0.begriff" ist "Baum"
    Und das Feld "karten.0.definition" ist "tree"
    Und das Feld "karten.0.lernblock_id" ist "{block:Gewählt}"

  Szenario: Ohne Lernstand ist die Statusliste leer
    Wenn ich "/api/sync/pull/" abrufe
    Dann das Feld "status" hat 0 Einträge

  Szenario: Der Abruf liefert den eigenen Lernstand
    Angenommen die Karte "Haus" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
    Wenn ich "/api/sync/pull/" abrufe
    Dann das Feld "status" hat 1 Einträge
    Und das Feld "status.0.fach" ist "3"
    Und das Feld "status.0.karte_id" ist "{karte:Haus}"

  Szenario: Der Abruf liefert nie den Lernstand eines anderen Kontos
    Angenommen die Karte "Haus" steht für "tom" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich "/api/sync/pull/" abrufe
    Dann das Feld "status" hat 0 Einträge

  Szenario: Mit Blockangabe kommen genau diese Blöcke, auch ungewählte
    Wenn ich "/api/sync/pull/?bloecke={block:Anderer}" abrufe
    Dann das Feld "lernbloecke" hat 1 Einträge
    Und das Feld "lernbloecke.0.name" ist "Anderer"
    Und das Feld "karten" hat 1 Einträge

  Szenario: Unsinn in der Blockangabe wird übergangen und liefert die gewählten
    Wenn ich "/api/sync/pull/?bloecke=abc,,x" abrufe
    Dann das Feld "lernbloecke.0.name" ist "Gewählt"

  Szenario: Ein Konto ohne Auswahl bekommt leere Listen
    Angenommen ich bin als "tom" angemeldet
    Wenn ich "/api/sync/pull/" abrufe
    Dann das Feld "lernbloecke" hat 0 Einträge
    Und das Feld "karten" hat 0 Einträge

  Szenario: Anonyme werden zur Anmeldung umgeleitet
    Angenommen ich bin nicht angemeldet
    Wenn ich "/api/sync/pull/" abrufe
    Dann der Dienst leitet nach "/login/?next=/api/sync/pull/" weiter

  # --- push --------------------------------------------------------------------------------

  Szenario: Eine richtige Offline-Antwort wird verbucht
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "karte_id": {karte:Haus}, "richtig": true, "modus": "klassisch"}
      """
    Dann antwortet der Dienst mit Status 200
    Und das Feld "success" ist "True"
    Und das Feld "neuer_status.fach" ist "2"
    Und die Karte "Haus" steht für "lena" in Stufe 2 und ist in 2 Tagen fällig
    Und es gibt 1 Lernergebnisse für "lena", davon 1 richtige
    Und die Statistik von "lena" zählt 1 gelernte und 1 richtige Antworten

  Szenario: Eine falsche Offline-Antwort stellt die Karte zurück
    Angenommen die Karte "Haus" steht für "lena" in Stufe 4 und ist in 7 Tagen fällig
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "karte_id": {karte:Haus}, "richtig": false}
      """
    Dann das Feld "neuer_status.fach" ist "1"
    Und die Statistik von "lena" zählt 1 gelernte und 0 richtige Antworten

  Szenario: Ohne Angabe zu richtig zählt die Offline-Antwort als falsch
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "karte_id": {karte:Haus}}
      """
    Dann das Feld "neuer_status.fach" ist "1"

  # Befund KK-24: Heute HTTP 500 bzw. Serie auch bei falscher Antwort.
  @befund
  Szenario: Eine falsche Offline-Antwort setzt die Serie nicht (wie online)
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "karte_id": {karte:Haus}, "richtig": false}
      """
    Dann die Statistik von "lena" hat die Serie 0

  Szenario: Eine unbekannte Karte ist 404 mit JSON
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "karte_id": 999999, "richtig": true}
      """
    Dann antwortet der Dienst mit Status 404
    Und das Feld "error" ist "Karte not found"

  Szenario: Eine Karte ohne Angabe der Nummer ist 404
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "richtig": true}
      """
    Dann antwortet der Dienst mit Status 404

  Szenario: Ungültiges JSON ist 400
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {kein json
      """
    Dann antwortet der Dienst mit Status 400
    Und das Feld "error" ist "Invalid JSON"

  Szenario: Ein unbekannter Typ ist 400
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "zauber"}
      """
    Dann antwortet der Dienst mit Status 400
    Und das Feld "error" ist "Unknown action type"

  Szenario: Ohne CSRF-Token wird der Push abgewiesen
    Wenn ich ohne CSRF-Token an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "karte_id": 1, "richtig": true}
      """
    Dann antwortet der Dienst mit Status 403

  # Befund KK-24: Heute HTTP 500 bzw. Serie auch bei falscher Antwort.
  @befund
  Szenario: Eine Karte-Nummer, die keine Zahl ist, ist 404 oder 400 mit JSON
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      {"type": "antwort", "karte_id": "abc", "richtig": true}
      """
    Dann antwortet der Dienst mit Status 400

  # Befund KK-24: Heute HTTP 500 bzw. Serie auch bei falscher Antwort.
  @befund
  Szenario: Ein JSON, das kein Objekt ist, ist 400 mit JSON
    Wenn ich an "/api/sync/push/" das JSON sende:
      """
      [1, 2]
      """
    Dann antwortet der Dienst mit Status 400

  Szenario: Die Seite für Offline-Lernen listet die gewählten Blöcke mit Kartenzahl
    Wenn ich "/lernen/offline/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "verfuegbare-bloecke"
    Und die Antwort enthält den Text ""karten_anzahl": 2"
    Und die Antwort enthält den Text "Anderer" nicht
