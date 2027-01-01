# language: de
Funktionalität: CSRF, Cookies, Kopfzeilen und Django-Admin
  Alle POST verlangen das CSRF-Token (Formularfeld ``csrfmiddlewaretoken`` oder Kopfzeile
  ``X-CSRFToken``), auch ``/health/`` und die Anmeldung. Die Anwendung setzt hinter dem Proxy auf
  ``X-Forwarded-Proto``; Cookies tragen keine ``Secure``-Marke, weil die Einstellungen sie nicht setzen.

  Szenario: Ein falsches Token wird abgewiesen
    Angenommen es gibt das Konto "lena"
    Wenn ich an "/login/" sende:
      | Feld                | Wert       |
      | csrfmiddlewaretoken | falsch     |
      | username            | lena       |
      | password            | {kennwort} |
    Dann antwortet der Dienst mit Status 403

  Szenario: Ohne Cookie hilft auch ein gültiges Formulartoken nicht
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/" das Formular an "/login/" ohne Cookie absende
    Dann antwortet der Dienst mit Status 403

  Szenario: Das CSRF-Cookie gilt für ein Jahr
    Wenn ich "/login/" abrufe
    Dann die Kopfzeile "set-cookie" enthält "SameSite=Lax"
    Und die Kopfzeile "set-cookie" enthält "Max-Age=31449600"

  Szenario: Das Sitzungs-Cookie ist nur für HTTP bestimmt
    Angenommen es gibt das Konto "lena"
    Wenn ich auf "/login/" das Formular an "/login/" absende:
      | Feld     | Wert       |
      | username | lena       |
      | password | {kennwort} |
    Dann die Kopfzeile "set-cookie" enthält "HttpOnly"
    Und die Kopfzeile "set-cookie" enthält "sessionid="

  Szenario: Die Antworten tragen die Sicherheitskopfzeilen von Django
    Wenn ich "/login/" abrufe
    Dann die Kopfzeile "x-frame-options" ist "DENY"
    Und die Kopfzeile "x-content-type-options" ist "nosniff"
    Und die Kopfzeile "referrer-policy" ist "same-origin"
    Und die Kopfzeile "cross-origin-opener-policy" ist "same-origin"

  # Rust liefert bewusst CSP script-src 'self' (ADR 0002 Nr. 8, ADR 0005); geprüft im Web-Adapter.
  @nur_django
  Szenario: Es gibt keine Content-Security-Policy
    Wenn ich "/login/" abrufe
    Dann die Antwort hat keine Kopfzeile "content-security-policy"

  Szenario: Die Anwendung liefert HTML als UTF-8
    Wenn ich "/login/" abrufe
    Dann die Kopfzeile "content-type" ist "text/html; charset=utf-8"

  # Den Django-Admin gibt es in der Rust-Fassung nicht (ADR 0002 Nr. 7).
  @nur_django
  Szenario: Der Django-Admin schickt Anonyme zur Admin-Anmeldung
    Wenn ich "/admin/" abrufe
    Dann der Dienst leitet nach "/admin/login/?next=/admin/" weiter

  # Den Django-Admin gibt es in der Rust-Fassung nicht (ADR 0002 Nr. 7).
  @nur_django
  Szenario: Die Admin-Anmeldeseite ist offen
    Wenn ich "/admin/login/" abrufe
    Dann antwortet der Dienst mit Status 200

  # Den Django-Admin gibt es in der Rust-Fassung nicht (ADR 0002 Nr. 7).
  @nur_django
  Szenario: Ein Lernender kommt nicht in den Django-Admin
    Angenommen ich bin als "lena" angemeldet
    Wenn ich "/admin/" abrufe
    Dann der Dienst leitet nach "/admin/login/?next=/admin/" weiter

  # Den Django-Admin gibt es in der Rust-Fassung nicht (ADR 0002 Nr. 7).
  @nur_django
  Szenario: Ein Mitarbeiter ohne Berechtigungen betritt den Django-Admin
    Angenommen ich bin als Mitarbeiter "chef" angemeldet
    Wenn ich "/admin/" abrufe
    Dann antwortet der Dienst mit Status 200
