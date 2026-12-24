# language: de
Funktionalität: Trennung der Lernenden
  Karteikarten kennt keine Mandanten. Lerninhalte (Blöcke, Karten, Bücher) gehören allen und sind
  für jeden Angemeldeten lesbar und übbar. Getrennt sind je Konto: Auswahl der Blöcke,
  Lernstand je Karte, Statistik, Tests, temporäre Kartenauswahl (Sitzung) und bevorzugter Modus.

  Grundlage:
    Angenommen es gibt das Konto "lena"
    Und es gibt das Konto "tom"
    Und es gibt den Lernblock "Vokabeln"
    Und der Lernblock "Vokabeln" enthält die Karten:
      | Begriff | Definition |
      | Haus    | house      |
    Und das Konto "lena" hat den Lernblock "Vokabeln" gewählt
    Und ich bin als "lena" angemeldet

  Szenario: Eine Antwort ändert nur den Lernstand des antwortenden Kontos
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert |
      | richtig | true |
    Dann die Karte "Haus" steht für "lena" in Stufe 2
    Und es gibt für "tom" keinen Kartenstatus zur Karte "Haus"

  Szenario: Die Statistik eines Kontos bleibt bei den eigenen Antworten
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert |
      | richtig | true |
    Dann die Statistik von "lena" zählt 1 gelernte und 1 richtige Antworten
    Und die Statistik von "tom" zählt 0 gelernte und 0 richtige Antworten

  Szenario: Ein Konto ohne Auswahl übt trotzdem einen fremden Block
    Angenommen ich bin als "tom" angemeldet
    Wenn ich "/lernblock/{block:Vokabeln}/lernen/klassisch/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Haus"

  Szenario: Der Lernblock-Detail steht jedem Angemeldeten offen
    Angenommen ich bin als "tom" angemeldet
    Wenn ich "/lernblock/{block:Vokabeln}/" abrufe
    Dann antwortet der Dienst mit Status 200

  Szenario: Ein Konto beantwortet Karten von Blöcken, die es nicht gewählt hat
    Angenommen ich bin als "tom" angemeldet
    Wenn ich an "/api/karte/{karte:Haus}/antwort/" sende:
      | Feld    | Wert |
      | richtig | true |
    Dann antwortet der Dienst mit Status 200
    Und die Karte "Haus" steht für "tom" in Stufe 2

  Szenario: Der bevorzugte Modus gehört dem Konto
    Wenn ich an "/lernblock/{block:Vokabeln}/modus/" sende:
      | Feld  | Wert   |
      | modus | tippen |
    Dann der bevorzugte Modus von "lena" ist "tippen"
    Und der bevorzugte Modus von "tom" ist "klassisch"

  Szenario: Die Fortschrittsseite zählt nur die gewählten Blöcke des Kontos
    Angenommen ich bin als "tom" angemeldet
    Wenn ich "/fortschritt/" abrufe
    Dann antwortet der Dienst mit Status 200
    Und die Antwort enthält den Text "Vokabeln" nicht

  Szenario: Die Benutzerliste ist Sache der Mitarbeiter
    Wenn ich "/admin-benutzer/" abrufe
    Dann der Dienst leitet nach "/" weiter
