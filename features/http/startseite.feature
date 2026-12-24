# language: de
Funktionalität: Startseite, Blockauswahl, Fortschritt und Profil
  Die Startseite zeigt nur die vom Konto gewählten Lernblöcke. Wählen und Abwählen betrifft nur
  die Zuordnung, nie den Lernstand. Das Profil ändert Namen und bevorzugte Jahrgangsstufe.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt das Schulfach "Englisch"
    Und es gibt das Schulfach "Mathe"
    Und es gibt den Lernblock "Unit 1" im Schulfach "Englisch"
    Und es gibt den Lernblock "Brüche" im Schulfach "Mathe"
    Und es gibt den Lernblock "Ungewählt"
    Und der Lernblock "Unit 1" enthält die Karten:
      | Begriff | Definition |
      | house   | Haus       |
      | tree    | Baum       |
    Und der Lernblock "Brüche" enthält die Karten:
      | Begriff | Definition |
      | Zähler  | oben       |
    Und das Konto "lena" hat den Lernblock "Unit 1" gewählt
    Und das Konto "lena" hat den Lernblock "Brüche" gewählt
    Und das Konto "tom" hat den Lernblock "Brüche" gewählt
    Und ich bin als "lena" angemeldet

  Szenario: Die Startseite zeigt die gewählten Blöcke
    Wenn ich "/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Unit 1"
    Und die Antwort enthält den Text "Brüche"

  Szenario: Die Startseite zeigt keinen ungewählten Block
    Wenn ich "/" abrufe
    Dann die Antwort enthält den Text "Ungewählt" nicht

  Szenario: Ein Konto ohne Auswahl sieht eine leere Startseite
    Angenommen ich bin als "neu" angemeldet
    Wenn ich "/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Unit 1" nicht

  Szenario: Fällige Karten zeigen den Block als heute zu üben
    Wenn ich "/" abrufe
    Dann die Antwort enthält den Text "Heute üben"

  Szenario: Sind alle Karten für später fällig, wartet der Block
    Angenommen die Karte "Zähler" steht für "lena" in Stufe 3 und ist in 3 Tagen fällig
    Und das Konto "lena" hat keine anderen gewählten Blöcke
    Wenn ich "/" abrufe
    Dann die Antwort enthält den Text "In 3 Tagen fällig"

  Szenario: Der Schulfach-Filter blendet andere Fächer aus
    Wenn ich "/?fach={fach:Englisch}" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Unit 1"
    Und die Antwort enthält den Text "Brüche" nicht

  Szenario: Ein unsinniger Schulfach-Filter wird ignoriert
    Wenn ich "/?fach=abc" abrufe
    Dann die Antwort enthält den Text "Unit 1"
    Und die Antwort enthält den Text "Brüche"

  Szenario: Der Fortschritt zählt nur die gewählten Blöcke
    Wenn ich "/fortschritt/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Unit 1"
    Und die Antwort enthält den Text "Ungewählt" nicht

  Szenario: Der Fortschritt eines einzelnen Blocks
    Wenn ich "/lernblock/{block:Unit 1}/fortschritt/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Unit 1"

  Szenario: Das Menü Mehr zeigt Verwaltung nur im Staff-Abschnitt
    Wenn ich "/mehr/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "/admin-benutzer/" nicht

  Szenario: Das Menü Mehr zeigt dem Mitarbeiter die Verwaltung
    Angenommen ich bin als Mitarbeiter "chef" angemeldet
    Wenn ich "/mehr/" abrufe
    Dann die Antwort enthält den Text "/admin-benutzer/"

  # --- Blockauswahl -----------------------------------------------------------------------

  Szenario: Die Blockauswahl listet alle Blöcke und markiert die gewählten
    Wenn ich "/meine-lernbloecke/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Unit 1"
    Und die Antwort enthält den Text "Ungewählt"

  Szenario: Die Blockauswahl lässt sich auf die gewählten einschränken
    Wenn ich "/meine-lernbloecke/?ausgewaehlt=1" abrufe
    Dann die Antwort enthält den Text "Unit 1"
    Und die Antwort enthält den Text "Ungewählt" nicht

  Szenario: Die Blockauswahl lässt sich nach Schulfach filtern
    Wenn ich "/meine-lernbloecke/?fach={fach:Mathe}" abrufe
    Dann die Antwort enthält den Text "Brüche"
    Und die Antwort enthält den Text "Unit 1" nicht

  Szenario: Das Speichern setzt die Auswahl der sichtbaren Blöcke
    Wenn ich an "/meine-lernbloecke/speichern/" sende:
      | Feld     | Wert                                 |
      | bloecke  | {block:Ungewählt}                    |
      | sichtbar | {block:Unit 1} \| {block:Brüche} \| {block:Ungewählt} |
    Dann der Dienst leitet nach "/meine-lernbloecke/" weiter
    Und das Konto "lena" hat 1 gewählte Lernblöcke
    Und der Lernblock "Ungewählt" ist für "lena" gewählt

  Szenario: Das Speichern meldet die Anzahl auf der Folgeseite
    Wenn ich an "/meine-lernbloecke/speichern/" sende:
      | Feld     | Wert                                 |
      | bloecke  | {block:Unit 1}                       |
      | sichtbar | {block:Unit 1} \| {block:Brüche}     |
    Und ich "/meine-lernbloecke/" abrufe
    Dann die Antwort enthält den Text "du lernst jetzt 1 Blöcke"

  Szenario: Ein Block, der nicht sichtbar war, bleibt bei der Auswahl unberührt
    Wenn ich an "/meine-lernbloecke/speichern/" sende:
      | Feld     | Wert           |
      | bloecke  | {block:Unit 1} |
      | sichtbar | {block:Unit 1} |
    Dann das Konto "lena" hat 2 gewählte Lernblöcke
    Und der Lernblock "Brüche" ist für "lena" gewählt

  Szenario: Ein gewählter, aber nicht sichtbarer Block wird nicht übernommen
    Wenn ich an "/meine-lernbloecke/speichern/" sende:
      | Feld     | Wert                 |
      | bloecke  | {block:Ungewählt}    |
      | sichtbar | {block:Unit 1}       |
    Dann das Konto "lena" hat 1 gewählte Lernblöcke
    Und der Lernblock "Brüche" ist für "lena" gewählt

  Szenario: Das Abwählen behält den Lernstand der Karten
    Angenommen die Karte "house" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig
    Wenn ich an "/meine-lernbloecke/speichern/" sende:
      | Feld     | Wert           |
      | sichtbar | {block:Unit 1} |
    Dann das Konto "lena" hat 1 gewählte Lernblöcke
    Und die Karte "house" steht für "lena" in Stufe 3 und ist in 4 Tagen fällig

  Szenario: Die Auswahl eines Kontos ändert nicht die eines anderen
    Wenn ich an "/meine-lernbloecke/speichern/" sende:
      | Feld     | Wert           |
      | sichtbar | {block:Brüche} |
    Dann das Konto "lena" hat 1 gewählte Lernblöcke
    Und das Konto "tom" hat 1 gewählte Lernblöcke

  # --- Profil -----------------------------------------------------------------------------

  Szenario: Das Profil zeigt sich mit den Jahrgangsstufen
    Angenommen es gibt die Jahrgangsstufe 7
    Wenn ich "/profil/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "7. Klasse"

  Szenario: Das Profil speichert den Namen
    Wenn ich an "/profil/" sende:
      | Feld       | Wert    |
      | first_name | Lena    |
      | last_name  | Lernbär |
    Dann der Dienst leitet nach "/profil/" weiter
    Und das Konto "lena" heißt "Lena" "Lernbär"

  Szenario: Das Profil speichert die bevorzugte Jahrgangsstufe
    Angenommen es gibt die Jahrgangsstufe 7
    Wenn ich an "/profil/" sende:
      | Feld          | Wert          |
      | jahrgangsstufe | {klasse:7}   |
    Dann der Dienst leitet nach "/profil/" weiter
    Und die bevorzugte Jahrgangsstufe von "lena" ist {klasse:7}

  Szenario: Eine leere Jahrgangsstufe löscht die Vorgabe
    Angenommen es gibt die Jahrgangsstufe 7
    Und ich habe die Jahrgangsstufe 7 vorgewählt
    Wenn ich an "/profil/" sende:
      | Feld           | Wert |
      | jahrgangsstufe |      |
    Dann der Dienst leitet nach "/profil/" weiter
    Und das Konto "lena" hat keine bevorzugte Jahrgangsstufe

  # Befund KK-21: Heute HTTP 500.
  @befund
  Szenario: Eine Jahrgangsstufe, die keine Zahl ist, wird mit einer Fehlermeldung abgewiesen
    Wenn ich an "/profil/" sende:
      | Feld           | Wert |
      | jahrgangsstufe | abc  |
    Dann antwortet der Dienst mit Status 200
    Und das Konto "lena" hat keine bevorzugte Jahrgangsstufe

  # Befund KK-21: Heute HTTP 500.
  @befund
  Szenario: Eine Jahrgangsstufe, die es nicht gibt, wird mit einer Fehlermeldung abgewiesen
    Wenn ich an "/profil/" sende:
      | Feld           | Wert   |
      | jahrgangsstufe | 999999 |
    Dann antwortet der Dienst mit Status 200
    Und das Konto "lena" hat keine bevorzugte Jahrgangsstufe

  Szenario: Das Profil ohne CSRF-Token wird abgewiesen
    Wenn ich ohne CSRF-Token an "/profil/" sende:
      | Feld       | Wert |
      | first_name | Lena |
    Dann antwortet der Dienst mit Status 403
