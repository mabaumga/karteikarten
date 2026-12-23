# ADR 0002: Anmeldung, Kennwörter, Sitzungen und Rollen der Rust-Fassung

- **Status:** Vorgeschlagen (23.12.2026), Entscheidung bei Marc (Fragen in `rust/docs/vorarbeit.md`)
- **Ticket:** KK-27 (Sammelticket KK-25), Audit-Fragen 6, 7, 8 und 16 (Django-Admin)
- **Grundlage:** Szenarien `anmeldung`, `rollen`, `sicherheit` (PR #86), Korrektur KK-20 (PR #87),
  Chassis-Crates `chassis-zugang`, `chassis-sitzung`, `chassis-csrf` (chassis PR #103)

## Kontext (gemessen an Django, nicht an der Doku)

- Anmeldung über Django `LoginView` unter `/login/`, Abmelden nur per `POST /logout/`, kein OIDC.
  Lokale Konten in `auth_user`; Standard-Hasher, Hash-Format `pbkdf2_sha256$<iter>$<salt>$<hash>`;
  keine `AUTH_PASSWORD_VALIDATORS`; keine Anmeldesperre (kein `axes`).
- Sitzung: Django-DB-Sitzung (`django_session`, Cookie `sessionid`, HttpOnly, ohne `Secure`,
  Laufzeit 2 Wochen). Sie trägt außer der Anmeldung drei Werte: Kartenauswahl je Block, die
  Sitzungsleiste beim Lernen und die zuletzt gezeigte Karte (`views.py`, `SESSION_*`).
- CSRF: Cookie `csrftoken` (ein Jahr, nicht HttpOnly, weil das JavaScript es liest), Formularfeld
  `csrfmiddlewaretoken` oder Kopfzeile `X-CSRFToken`; POST ohne Token 403, überall.
- Rollen: anonym, Lernender (angemeldet), Mitarbeiter (`is_staff`); Superuser nur für `/admin/`.
  Lernender auf Verwaltungsroute: **302 auf `/`**, nie 403; fremder Übungstest 404.
- Pflicht zum Kennwortwechsel (`BenutzerStatistik.muss_passwort_aendern`, gesetzt beim Anlegen und
  Zurücksetzen durch Mitarbeiter): **greift heute nie** (KK-20). PR #87 repariert die Middleware; erst
  danach müssen markierte Konten wechseln.

## Entscheidung (vorgeschlagen)

1. **Kennwörter:** Die Rust-Fassung prüft die vorhandenen `pbkdf2_sha256`-Hashes aus `auth_user`
   (`chassis-zugang`, Iterationszahl aus dem Hash). Neue Kennwörter schreibt sie im selben Format mit
   der Iterationszahl der Django-Fassung zum Zeitpunkt des Umschaltens. Kein Nachrechnen alter Hashes
   beim Anmelden (wie FinanceHub W33); keine Kennwortregeln, weil Django keine hat.
2. **Sitzungen:** eigene Tabelle `rs_sitzung` (gespeichert nur der SHA-256 des Tokens, Ablauf
   2 Wochen wie Django), Cookie mit eigenem Namen, HttpOnly, `SameSite=Lax`. Die drei Sitzungswerte
   liegen als JSON-Spalte an der Sitzung und enden mit ihr (gleiche Lebensdauer wie bei Django).
   `django_session` bleibt unberührt.
3. **Einmalige Neuanmeldung:** Wer umschaltet, meldet sich einmal neu an; Kartenauswahl und
   Sitzungsleiste gehen dabei verloren (in Django sind sie ebenfalls flüchtig). Voraussetzung, damit
   dabei keine Offline-Antworten verloren gehen: KK-38 vor dem Umschalten.
4. **Login-Sperre neu** (bewusste Abweichung): 5 Fehlversuche je Adresse und Benutzername sperren
   30 Minuten, schon der fünfte antwortet 429; unbekannte Konten kosten dieselbe Rechenzeit
   (Scheinhash). So in SwimManager und FinanceHub (`chassis-zugang`).
5. **Pflicht zum Kennwortwechsel:** Rust bildet das **korrekte** Verhalten ab (wie nach #87):
   markierte Konten werden auf `/passwort-aendern/` geleitet, frei bleiben genau
   `passwort_aendern`, `logout`, `login`, `manifest`, `service_worker`; unbekannte Adressen bleiben 404.
   Ob die Pflicht wirksam wird, entscheidet Marc **mit dem Merge von #87** (Frage 1 der Liste);
   Rust folgt dem, was dann auf `main` gilt.
6. **Rollen:** Lernender und Mitarbeiter aus `is_staff`, Prüfung in der Domain; Statuscodes wie
   `rollen.feature` (302 auf `/`, nicht 403; 404 vor 403 bei unbekannter Id für Mitarbeiter).
   403 wäre eine Verbesserung nach dem Umschalten (Frage 2).
7. **Django-Admin entfällt** in der Rust-Fassung (Frage 7). Benutzer, Blöcke, Karten, Bücher und die
   Sicherung haben eigene Seiten (`/admin-benutzer/`, `/admin-backup/` usw.); `is_superuser` verliert
   damit seine einzige Wirkung. `admin.py` (168 Zeilen) wird nicht nachgebaut.
8. **Cookies und Kopfzeilen** (bewusste Abweichung, Frage 3): hinter dem Proxy tragen Sitzungs- und
   CSRF-Cookie `Secure`; CSP `script-src 'self'` (ADR 0005). Die Szenarien `sicherheit.feature`
   „Cookies tragen keine Secure-Marke“ und „Es gibt keine Content-Security-Policy“ werden dafür je
   Fassung gekennzeichnet, nicht gelöscht.
9. **CSRF** wie Django (`chassis-csrf`): Cookie `csrftoken` bleibt für das JavaScript lesbar,
   Prüfung vor der Anmeldeprüfung (wie Djangos Middleware), Kopfzeile `X-CSRFToken` und Feld
   `csrfmiddlewaretoken`. Ob `chassis-csrf` die Kopfzeile schon liest, ist in Welle 3 zu prüfen.
10. `auth_user.last_login` schreibt Rust beim Anmelden wie Django (die Rust-Fassung schreibt die
    Django-Tabellen ohnehin; anders als FinanceHub U6).

## Alternativen

- **Django-Sitzungen weiterlesen** (`django_session` dekodieren, signiert mit `SECRET_KEY`): keine
  Neuanmeldung, aber Rust müsste Djangos Signatur und Serialisierung nachbauen. Verworfen (Muster der
  Flotte, Aufwand ohne Nutzen bei wenigen Konten).
- **Kennwörter neu vergeben** statt Hashes übernehmen: verworfen, `chassis-zugang` prüft Djangos
  Format bereits gegen Django-Vektoren.
- **Zentrale Anmeldung (OIDC, `chassis-oidc`)**: nicht jetzt. karteikarten ist `landschaft:
  eigenstaendig`, Lernende haben keine Portal-Konten. Eigenes Vorhaben, falls gewünscht.

## Folgen

- Alle Konten melden sich nach dem Umschalten einmal neu an; Hinweis an die Lernenden vorher.
- Szenarien `anmeldung` (43) und `rollen` (174) gelten unverändert für beide Fassungen, außer den
  gekennzeichneten Abweichungen (Sperre, Secure, CSP).

## Rückweg

Django-Container wieder starten: `auth_user` ist dieselbe Tabelle (in Rust geänderte Kennwörter
gelten in Django, gleiches Format), `django_session` ist unverändert, `rs_sitzung` wird ignoriert.
Alle melden sich erneut an.
