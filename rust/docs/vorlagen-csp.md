# CSP-Funde je Vorlage (Arbeitsliste für Welle 5, KK-36)

Stand 24.12.2026, `origin/main` `cc7f37a`, `src/karteikarten/templates/`. Gilt mit ADR 0005; die
Django-Vorlagen werden nicht umgebaut, die Liste sagt, was die askama-Fassung je Datei anders lösen
muss. Zählweise: `grep -oE ' on[a-z]+="'`, `grep -c 'confirm('`, `grep -o 'style="'`,
`grep -c '<script>'` (Inline-Skript ohne `src`), `grep -c 'cdn\.'`.

| Datei | `on…=` | `confirm()` | `style=` | Inline-`<script>` | CDN |
|---|---|---|---|---|---|
| `karteikarten/admin/backup_liste.html` | 0 | 0 | 1 | 0 | 0 |
| `karteikarten/admin/benutzer_liste.html` | 1 | 1 | 0 | 0 | 0 |
| `karteikarten/base.html` | 0 | 0 | 1 | 1 | 3 |
| `karteikarten/_blockfortschritt_klein.html` | 0 | 0 | 3 | 0 | 0 |
| `karteikarten/_blockzeile.html` | 0 | 0 | 2 | 0 | 0 |
| `karteikarten/buch_detail.html` | 0 | 0 | 1 | 0 | 0 |
| `karteikarten/buch_form.html` | 1 | 1 | 0 | 0 | 0 |
| `karteikarten/_erstversuch.html` | 0 | 0 | 2 | 0 | 0 |
| `karteikarten/fortschritt.html` | 0 | 0 | 1 | 0 | 0 |
| `karteikarten/js/offline-learning.js` | 3 | 0 | 5 | 0 | 0 |
| `karteikarten/kapitel_form.html` | 1 | 1 | 0 | 0 | 0 |
| `karteikarten/kartenauswahl.html` | 4 | 0 | 3 | 1 | 0 |
| `karteikarten/karten_liste.html` | 1 | 1 | 0 | 0 | 0 |
| `karteikarten/_kartenzustand.html` | 0 | 0 | 7 | 0 | 0 |
| `karteikarten/lernansicht.html` | 0 | 0 | 2 | 0 | 0 |
| `karteikarten/lernblock_detail.html` | 0 | 0 | 4 | 1 | 0 |
| `karteikarten/lernblock_fortschritt.html` | 0 | 0 | 4 | 0 | 0 |
| `karteikarten/lernen_fertig.html` | 0 | 0 | 1 | 0 | 0 |
| `karteikarten/lernen_karte.html` | 3 | 0 | 2 | 1 | 0 |
| `karteikarten/lernen_kombiniert_auswahl.html` | 2 | 0 | 0 | 1 | 0 |
| `karteikarten/lernen_kombiniert_fertig.html` | 0 | 0 | 1 | 0 | 0 |
| `karteikarten/lernen_kombiniert_karte.html` | 3 | 0 | 2 | 1 | 0 |
| `karteikarten/lernen_kombiniert_mc.html` | 1 | 0 | 0 | 1 | 0 |
| `karteikarten/lernen_multiple_choice.html` | 1 | 0 | 0 | 1 | 0 |
| `karteikarten/lernen_offline.html` | 0 | 1 | 1 | 1 | 0 |
| `karteikarten/lernen_tippen.html` | 2 | 0 | 3 | 1 | 0 |
| `karteikarten/login.html` | 0 | 0 | 0 | 0 | 3 |
| `karteikarten/mehr.html` | 0 | 0 | 1 | 0 | 0 |
| `karteikarten/meine_lernbloecke.html` | 5 | 0 | 4 | 1 | 0 |
| `karteikarten/modus_waehlen.html` | 0 | 0 | 1 | 0 | 0 |
| `karteikarten/sw.js` | 0 | 0 | 0 | 0 | 4 |
| `karteikarten/test_detail.html` | 0 | 0 | 2 | 0 | 0 |
| `karteikarten/test_form.html` | 1 | 1 | 0 | 0 | 0 |
| **Summe** | **29** | **6** | **54** | **11** | **10** (3 Dateien) |

Hinweise:

- `base.html` hat keinen `on…`-Handler (ADR 0005 nannte dort 4; die Summe 29 stimmt). Sein
  Inline-Skript (CSRF-Hilfe, Anmeldung des Service Workers) wird `static/js/seite.js`.
- `js/offline-learning.js` erzeugt HTML mit 3 Handlern und 5 `style=`; im Neubau per
  `addEventListener` und Klassen.
- `sw.js` nennt das CDN viermal in der Vorab-Liste des Caches; mit Bootstrap unter `/static/` entfallen
  die Einträge (ADR 0003 Nr. 2).
- Die Partials `_kartenzustand.html` (7), `_blockfortschritt_klein.html` (3), `_blockzeile.html` (2)
  und `_erstversuch.html` (2) tragen fast nur Breiten von Fortschrittsbalken: eine Lösung
  (`<progress>` bzw. Stufenklassen) deckt 14 der 54 `style=` ab.
