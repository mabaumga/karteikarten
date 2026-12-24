# ADR 0005: Oberfläche der Rust-Fassung: Vorlagen 1:1, CSP ohne Inline, Bootstrap lokal, mobile first

- **Status:** Akzeptiert (entschieden 24.12.2026, Marc: ja; vorgeschlagen 23.12.2026)
- **Ticket:** Welle 5 (KK-36), geht in KK-16 auf; Audit-Frage 13
- **Gilt für:** die askama-Vorlagen der Rust-Fassung; die Django-Vorlagen werden **nicht** vorab umgebaut

## Kontext (gezählt auf `origin/main` `1cc1381`, `src/karteikarten/templates/`)

| Fund | Zahl | Wo |
|---|---|---|
| `on…=`-Handler | **29** (20 `onclick`, 5 `onsubmit`, 4 `onchange`), davon 3 in `js/offline-learning.js` (erzeugtes HTML) | 15 Dateien, am meisten `meine_lernbloecke.html` (5), `kartenauswahl.html` (4); Liste je Datei: `rust/docs/vorlagen-csp.md` |
| `confirm()` | 6 (5 als `onsubmit="return confirm(…)"`, 1 in einem Inline-Skript) | Bücher, Kapitel, Tests, Karten, Benutzer, Offline-Blöcke |
| `style="…"` | **54** (mit den JS-Dateien) | Fortschrittsbalken (`width`), Abstände, Farben |
| Dateien mit `<script` | **12**, davon 11 mit Inline-Skript | `base.html` (CSRF-Hilfe, Worker-Anmeldung), Lernseiten (Antworten per `fetch`) |
| CDN | 3 Dateien: `base.html`, `login.html`, `sw.js` | Bootstrap 5.3.2 (CSS, JS-Bundle), Bootstrap Icons 1.11.1 von `cdn.jsdelivr.net` |
| Alpine, HTMX | **keine** (Doku falsch, KK-19) | – |

Zählweise: `grep -rEo 'on[a-z]+="'` ohne den Treffer `content=`, `grep -rEo 'style="'`,
`grep -rl '<script'`. JavaScript, das Stile per CSSOM setzt (`el.style.…`, `cssText` in `sync.js`),
verletzt `style-src 'self'` nicht und bleibt.

## Entscheidung

1. **Je Django-Vorlage eine askama-Vorlage, 1:1** im Aussehen und Verhalten. Verbesserungen werden in
   `rust/docs/verbesserungen.md` gesammelt und erst nach dem Umschalten umgesetzt.
2. **Bootstrap bleibt** (5.3.2 samt Icons, Dateien lokal unter `/static/`, Lizenz MIT), kein
   Umstieg auf Tailwind im Neubau (Abweichung vom Stack in L2-rust-web, begründet mit „1:1“; Tailwind
   wäre eine Verbesserung danach). HTMX kommt nicht hinzu.
3. **CSP** über `chassis-web`: `default-src 'self'; script-src 'self'; style-src 'self'`, kein
   `unsafe-inline`, keine fremden Quellen.
4. **Lösungen je Fund:**
   - `on…`-Handler: eine statische Datei `static/js/seite.js` mit Ereignis-Delegation über
     `data-`-Attribute (z. B. `data-aktion="…"`); `onchange`, das ein Formular abschickt, wird über
     dieselbe Datei verdrahtet, ohne Skript bleibt ein Knopf „Übernehmen“.
   - `confirm()`: `data-bestaetigen="Text"` am Formular, ausgewertet in `seite.js` (externe Datei,
     CSP-konform, Verhalten wie heute). Ohne Skript wird ohne Rückfrage abgeschickt, wie heute auch.
   - `style=`: feste Klassen (Bootstrap-Hilfsklassen oder `app.css`); Breiten von Fortschrittsbalken
     als `<progress>` bzw. Klassen in 5-%-Stufen.
   - Inline-Skripte: je Seite eine Datei unter `static/js/`, Daten per `data-`-Attribut oder
     `<script type="application/json">` (wird nicht ausgeführt, CSP-konform).
   - CDN: lokal ausliefern, auch im Service Worker (ADR 0003).
5. **Mobile first** wie heute (Bootstrap-Raster und Navigation der Django-Vorlagen); Sichtprüfung je Paket bei 360 px
   Breite und am Desktop. Ein Routentest prüft je Seite: kein `<script>` ohne `src`, kein `style=`,
   kein `on…=`.

## Alternativen

- **Django vorab CSP-fähig machen** (KK-16 in Python): verdoppelt die Arbeit an 41 Vorlagen, ohne dass
  die Django-Fassung lange weiterlebt. Verworfen, solange der Neubau beschlossen ist.
- **CSP mit Hashes/Nonces** für die Inline-Skripte: erlaubt `style=` trotzdem nicht und bindet jede
  Vorlage an eine Liste von Hashes. Verworfen.
- **Tailwind im Neubau:** jede Seite sähe anders aus; Verhalten und Verbesserung wären nicht mehr zu
  trennen (Avoid-Liste des Skills).

## Folgen

- Die Szenarien prüfen HTML nur grob (Status, Texte); die Sichtprüfung bleibt Handarbeit je Paket.
- `sicherheit.feature` „Es gibt keine Content-Security-Policy“ gilt nur für Django (ADR 0002 Nr. 8).

## Rückweg

Die Vorlagen der Django-Fassung bleiben unverändert im Repo; ein Rückweg auf Django bringt die alte
Oberfläche samt CDN zurück.
