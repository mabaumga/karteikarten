# HTTP-Szenarien

Gherkin-Szenarien, die den Dienst nur über HTTP ansprechen (KK-15, Audit-Fragen 1, 2 und 4 der
Rust-Migration, Sammelticket KK-14 und SW-131). Sie legen fest, was die Django-Fassung heute tut, und
sind der Maßstab für jede andere Fassung. **Django gilt:** Weicht ein Szenario von `docs/` ab, steht
es mit dem Ist-Verhalten da und die Abweichung unten in der Widerspruchsliste. Was ein Fehler ist,
steht als `@befund`-Szenario (Soll, erwarteter Fehlschlag) mit Ticket, bis er behoben ist.

| Wo | Was |
|---|---|
| `features/http/*.feature` | Szenarien, sprachneutral (Deutsch) |
| `tests/bdd/http/conftest.py` | Instanz, Welt des Szenarios, gemeinsame Schritte |
| `tests/bdd/http/test_<name>.py` | bindet `<name>.feature` |
| `tests/bdd/http/testdaten.py` | Saat per SQL (auch Sitzungen), austauschbar (`KK_SAAT=modul:Klasse`) |
| `tests/bdd/http/instanz.py` | startet die Anwendung (gunicorn); **die einzige Stelle, die Django kennt** |
| `tests/bdd/http/django_einstellungen/` | Einstellungen nur für die Instanz: Wegwerf-Datenbank und -Statik |
| `tests/bdd/http/client.py` | HTTP-Client (Standardbibliothek, Cookies, keine Weiterleitung, JSON, Datei-Upload) |
| `tests/bdd/http/test_ohne_django.py` | Wächter: kein Import von Django oder des Dienstes |

## Ausführen

Seit 2.0.0 (Rust-Dienst) laufen die Szenarien gegen das Rust-Programm:

```bash
make szenarien                                        # voller Lauf, schreibt den Stempel
rust/scripts/http-szenarien.sh test_kombiniert.py     # einzelne Dateien
rust/scripts/http-szenarien.sh 'test_lernen.py:antwort'
```

`rust/scripts/http-szenarien.sh` baut das Programm, legt eine Wegwerf-SQLite aus dem Schema-Abzug
an und setzt `KK_BASIS_URL`, `KK_DATENBANK_URL` und die Saat `saat_rust:RustTestdaten`; Szenarien
mit `@nur_django` laufen dort nicht. Der folgende Absatz beschreibt den Lauf ohne `KK_BASIS_URL`
gegen die Archiv-Fassung (Django), der nur noch über `make django-dod` läuft.

Die Anwendung läuft wie im Betrieb unter gunicorn mit `DEBUG=False` und gesammelter Statik
(Manifest-Speicher). Datenbank, Import-, Archiv- und Sicherungsordner liegen in einem
Wegwerf-Verzeichnis; der Import-Scheduler läuft mit Intervall 3600 s und findet nichts. Fremdsysteme
gibt es nicht. Zugangsdaten sind Wegwerfwerte, nie echte.

Gegen eine laufende Instanz, **nur mit Wegwerf-Datenbank** (die Daten bleiben liegen):

| Variable | Bedeutung |
|---|---|
| `KK_BASIS_URL` | Adresse der Instanz, z. B. `http://127.0.0.1:8000` |
| `KK_DATENBANK_URL` | ihre Datenbank: `sqlite:///pfad` |
| `KK_WEGWERFINSTANZ=ja` | Pflicht, wenn die Instanz nicht auf localhost läuft |
| `KK_SAAT` | `modul:Klasse`, andere Saat-Schicht (Schema, Sitzungsformat) |
| `KK_KENNWORT` | Kennwort der angelegten Konten |
| `KK_CSRF_FELD` | (Client) Name des CSRF-Formularfeldes, Django: `csrfmiddlewaretoken` |

Die Instanz braucht dann `SECRET_KEY=szenario-schluessel-nur-fuer-tests` (die Saat signiert Sitzungen
damit).

## Stand

**483 Szenarien** (plus ein Wächter) (Beispielzeilen einzeln gezählt), alle grün gegen die
Django-Fassung. Kein Lauf trägt mehr `@befund`: die 21 Läufe aus KK-20 bis KK-24 sind mit PR #87
behoben und regulär. Ausgeschlossen ist nichts außer dem Import-Scheduler und den Management-Befehlen
(KK-18; die Fachregeln des Imports prüft `tests/test_json_import.py`, die Rust-Fassung nimmt Dateien per
Upload an) sowie dem Verhalten des Service Workers im Browser (JavaScript, kein HTTP-Vertrag).

| Datei | Szenarien | Thema |
|---|---|---|
| `oeffentlich` | 12 | Anmeldeseite, Health, PWA-Hüllen, 404 |
| `anmeldung` | 43 | Anmeldung, Abmeldung, Kennwortwechsel, Pflicht zum Wechsel (KK-20) |
| `rollen` | 174 | Route × Rolle (anonym, Lernender, Mitarbeiter), 404 vs. Rückleitung, 405 |
| `startseite` | 27 | Dashboard, Blockauswahl, Fortschritt, Profil |
| `lernen` | 49 | Modi, Leitner-Stufen und Intervalle, Antworten, Eintippen, Zurücksetzen |
| `kartenauswahl` | 13 | temporäre Auswahl in der Sitzung |
| `kombiniert` | 17 | Lernen über mehrere Blöcke |
| `uebungssets` | 40 | Tests (Übungssets), Mandantengrenze (fremde Tests: 404) |
| `verwaltung` | 26 | Lernblöcke, Karten, CSV-Import |
| `buecher` | 17 | Bücher und Kapitel |
| `benutzer` | 20 | Benutzerverwaltung, Sicherung |
| `sync` | 21 | `api/sync/pull` und `push` |
| `mandanten` | 8 | Trennung der Lernenden |
| `sicherheit` | 11 | CSRF, Cookies, Kopfzeilen, Django-Admin |
| `widersprueche` | 5 | Adressen der Doku, die es nicht gibt |

## Rollen und Besonderheiten

Rollen: **anonym**, **Lernender** (angemeldet, kein `is_staff`), **Mitarbeiter** (`is_staff`) und
Superuser nur für `/admin/` (Django-Admin). Es gibt **keine Mandanten**: Lerninhalte gehören allen;
getrennt sind je Konto Blockauswahl, Lernstand, Statistik, Tests, Modus und die Sitzungsauswahl.

- **Anonym** → 302 auf `/login/?next=<Pfad>` bei jeder Route außer den offenen (siehe Tabelle).
  Auch die JSON-Schnittstelle antwortet so, nicht 401.
- **Lernender auf Verwaltungsroute** → 302 auf `/` (nie 403), auch bei POST. Ein Objekt, das es nicht
  gibt, ergibt für den Lernenden dort ebenfalls 302 (die Prüfung der Rolle kommt zuerst), für den
  Mitarbeiter 404.
- **Fremder Test** → 404, auch für Mitarbeiter (`get_object_or_404(..., benutzer=...)`).
- **POST ohne CSRF-Token** → 403, überall, auch `/health/`.
- **Nur-POST-Routen** (Löschen, Antworten, Zurücksetzen, Auswahl aufheben, Sync-Push, Abmelden) → 405
  bei GET (für Berechtigte), vorher 302 für Anonyme.

## Routentabelle (Rolle, Status)

„Anm.“ = irgendein angemeldetes Konto, „Staff“ = `is_staff`. Statuscodes gemessen, `L` = Rückleitung 302.

| Route | Methode | Zugang | Statuscodes |
|---|---|---|---|
| `/health/` | GET, POST | offen | 200; POST ohne Token 403 |
| `/login/` | GET/POST | offen | 200; POST richtig 302 (`next` nur lokal), falsch 200, ohne Token 403 |
| `/logout/` | POST | Anm. (offen) | GET 405, POST 302 `/login/` |
| `/manifest.json`, `/sw.js`, `/js/db.js`, `/js/sync.js`, `/js/offline-learning.js` | GET | offen | 200 |
| `/admin/…` | GET | Superuser/Staff | Anonym 302 `/admin/login/`, Mitarbeiter 200 |
| `/` , `/fortschritt/`, `/mehr/`, `/profil/` | GET (`/profil/` auch POST) | Anm. | 200; POST Profil 302, ungültige Stufe 200 mit Meldung (KK-21) |
| `/meine-lernbloecke/`, `/meine-lernbloecke/speichern/` | GET, POST | Anm. | 200; POST 302 |
| `/passwort-aendern/` | GET/POST | Anm. | 200; Erfolg 302 `/`, Fehler 200 |
| `/tests/`, `/tests/neu/` | GET/POST | Anm. | 200; Anlegen 302, Fehler 200 |
| `/tests/<pk>/` und `bearbeiten`, `lernen`, `lernen/<modus>`, `fortschritt` | GET (bearbeiten auch POST) | Anm., nur eigene | 200/302, fremd oder unbekannt **404** |
| `/tests/<pk>/loeschen`, `zuruecksetzen`, `karte/<pk>/entfernen` | POST | Anm., nur eigene | 302, fremd 404, GET 405 |
| `/lernblock/<pk>/` und `fortschritt`, `modus`, `auswahl`, `lernen`, `lernen/<modus>` | GET (modus, auswahl auch POST) | Anm. | 200/302, unbekannt 404 |
| `/lernblock/<pk>/in-test/`, `auswahl/aufheben/`, `lernen/zuruecksetzen/` | POST | Anm. | 302; ungültiges Ziel in `in-test` 404 (KK-23); GET 405 |
| `/lernen/alles/`, `/lernen/kombiniert/…`, `/lernen/offline/` | GET (`zuruecksetzen` POST) | Anm. | 200/302 |
| `/api/karte/<pk>/antwort/`, `/api/karte/<pk>/tippen/` | POST | Anm. | 200 JSON, unbekannt 404, ohne Token 403 |
| `/api/sync/pull/` | GET | Anm. | 200 JSON |
| `/api/sync/push/` | POST | Anm. | 200, 400, 404 JSON; 400 bei Nicht-Zahl/Nicht-Objekt (KK-24) |
| `/lernblock/neu/`, `/lernblock/<pk>/bearbeiten/`, `/karten/`, `/karten/neu/`, `/karten/import/`, `/karte/<pk>/bearbeiten/` | GET/POST | Staff | 200/302; Lernender **L** (302 `/`); unbekannt 404; doppelter Begriff 200 mit Meldung (KK-22) |
| `/lernblock/<pk>/loeschen/`, `/karte/<pk>/loeschen/` | POST | Staff | 302, GET 405, Lernender **L** |
| `/buecher/…`, `/kapitel/…` | GET/POST | Staff | 200/302/404, Lernender **L**; Löschen nur ohne Blöcke |
| `/admin-benutzer/…` | GET/POST | Staff | 200/302/404; eigenes Konto löschen 302 mit Meldung |
| `/admin-backup/`, `/admin-backup/erstellen/`, `/admin-backup/download/<name>/` | GET, POST | Staff | 200/302; unbekannte Datei 302, Pfad hinaus 404 |

## Befunde (`@befund`, Plane-Tickets)

Alle behoben mit PR #87 (Etiketten entfernt); die Tabelle bleibt als Herkunft der Szenarien.

| Ticket | Befund | Szenario |
|---|---|---|
| KK-20 | Pflicht zum Kennwortwechsel greift nie (`PasswordChangeRequiredMiddleware` liest `resolver_match`, in der Middleware noch leer) | `anmeldung.feature` |
| KK-21 | `/profil/` mit ungültiger Jahrgangsstufe: 500 | `startseite.feature` |
| KK-22 | Karte mit vorhandenem Begriff im Block: 500 (Anlegen, Bearbeiten) | `verwaltung.feature` |
| KK-23 | `in-test` mit fehlendem oder nicht numerischem Ziel: 500 | `uebungssets.feature` |
| KK-24 | `sync/push`: Nicht-Zahl und Nicht-Objekt: 500; falsche Antwort setzt die Serie (online nicht) | `sync.feature` |

Sobald ein Befund behoben ist, meldet pytest „XPASS“; dann das Etikett `@befund` entfernen.

## Widersprüche Doku gegen Code

Django gilt. Der Abgleich der Texte selbst ist KK-19.

1. **Intervalle:** `AGENTS.md` und `README.md` nennen 1/3/7/14/30 Tage; Code und
   `docs/FACHLICHE_BESCHREIBUNG.md` kennen 1/2/4/7/14 (Szenario „Die Leitner-Intervalle je Stufe“).
2. **Adressen:** `FACHLICHE_BESCHREIBUNG.md` Abschnitt 7 führt `/lernblock/`, `/karte/<id>/` und
   `/statistik/` auf; alle drei sind 404 (`widersprueche.feature`).
3. **Abgrenzung:** Abschnitt 9 nennt „Mehrbenutzer / Login“ als nicht umgesetzt; es gibt beides.
4. **Quellwurzel und Stack:** `AGENTS.md` sagt „flach im Repo-Root“ und „Alpine.js + HTMX“; der Code
   liegt unter `src/`, die Vorlagen kennen weder Alpine noch HTMX (Audit, KK-19).
5. **Rollen:** Die Doku nennt „Weiterleitung zum Dashboard“; gemessen ist 302 auf `/` (stimmt), nie 403.
6. **Pflicht zum Kennwortwechsel:** in der Doku als wirksam beschrieben, in Wahrheit tot (KK-20, behoben mit PR #87).

## Chassis-Kandidaten (Hinweis für die Rust-Fassung)

| Teil | Beobachtung aus den Szenarien |
|---|---|
| Anmeldung | PBKDF2-Hashes, `next` nur lokal, Abmelden nur POST, Sitzung bleibt nach Kennwortwechsel |
| Kennwortwechsel | Pflicht-Weiche mit Ausnahmeliste (`passwort_aendern`, `logout`, `login`, `manifest`, `service_worker`) |
| CSRF | Token als Formularfeld oder Kopfzeile `X-CSRFToken`, Cookie `csrftoken` ein Jahr, `SameSite=Lax` |
| Sitzung | `sessionid`, HttpOnly; trägt die Kartenauswahl je Block und die Sitzungsleiste |
| Health | JSON `status`, `version`, `timestamp`, `checks.datenbank` |
