# ADR 0003: PWA, Service Worker und Sync-API beim Wechsel auf Rust

- **Status:** Akzeptiert (entschieden 24.12.2026, Marc: ja; vorgeschlagen 23.12.2026)
- **Ticket:** KK-28 (Sammelticket KK-25), Welle 4 (KK-35), Fund KK-38
- **Grundlage:** `features/http/sync.feature` (21 Szenarien), `oeffentlich.feature` (PWA-Hüllen),
  `src/karteikarten/templates/karteikarten/sw.js`, `js/db.js`, `js/sync.js`, `js/offline-learning.js`

## Kontext

- Die PWA ist **kein Fremdsystem**: Nur das eigene Frontend spricht `GET /api/sync/pull/` (gewählte
  oder per `?bloecke=` genannte Lernblöcke, Karten, eigener Lernstand, `timestamp`) und
  `POST /api/sync/push/` (eine Antwort je Aufruf, `type: "antwort"`). Anonym: 302 auf die
  Anmeldeseite, kein 401. Fehler im Rumpf: JSON mit `error`.
- Der Service Worker liegt unter `/sw.js` (Geltungsbereich `/`), Cache `karteikarten-v3`,
  Strategie „erst Netz, dann Cache“, `skipWaiting` und `clients.claim`; `activate` löscht jeden
  Cache mit anderem Namen. Vorab gecacht: `/`, `/lernen/offline/`, die drei JS-Dateien und
  **Bootstrap von `cdn.jsdelivr.net`**.
- Offline-Antworten liegen in IndexedDB (`db.js`) in einer Warteschlange, `sync.js` lädt sie hoch.
- **Fund (KK-38):** `sync.js` löscht ein Element bei `response.ok`. Ohne gültige Sitzung folgt `fetch`
  der 302 zur Anmeldeseite und erhält 200: Das Element ist weg, beim Server kam nichts an. Beim
  Umschalten sind alle Sitzungen ungültig (ADR 0002), dieser Fall träfe also jedes Gerät mit offener
  Warteschlange.

## Entscheidung

1. **Vertrag 1:1:** Pfade, Methoden, Statuscodes und JSON-Felder der Sync-API sind die aus
   `sync.feature`; die Szenarien laufen unverändert gegen beide Fassungen. Kein Versionspräfix, keine
   neue Route.
2. **Keine lokale DB-Erweiterung:** IndexedDB-Name, Version und Stores bleiben, wie sie sind. Das
   JavaScript wandert unverändert mit, außer: Bootstrap aus `/static/`, ausgelagerte Inline-Handler
   (ADR 0005), Korrektur KK-38.
3. **Ablösen des alten Service Workers:** Die Rust-Fassung liefert `/sw.js` unter derselben Adresse
   mit neuem Cache-Namen (z. B. `karteikarten-rs1`) und `Cache-Control: no-cache`. Der Browser
   vergleicht `/sw.js` beim nächsten Besuch byteweise, installiert den neuen Worker, `activate` löscht
   `karteikarten-v3`. Kein `Clear-Site-Data`, kein Abmelden des Workers per Skript.
4. **Reihenfolge:** KK-38 wird in der **Django-Fassung** behoben und ausgerollt, bevor umgeschaltet
   wird. Weil der Worker „erst Netz“ arbeitet, lädt jede Seite online die korrigierte `sync.js`.
5. **Probe** mit installierter PWA gegen die alte Fassung, Offline-Antworten in der Warteschlange,
   dann Wechsel auf Rust (Schritt PWA in `rust/docs/uebernahme-probe.md`).

## Alternativen

- **Neuen Pfad für den Worker** (`/sw-v2.js`) und den alten per Skript abmelden: unnötig, der
  Byte-Vergleich unter gleicher Adresse genügt; ein zweiter Worker verlängert die Übergangszeit.
- **Sync-API in Rust mit 401 statt 302** für Anonyme: würde KK-38 serverseitig entschärfen, weicht
  aber vom Vertrag ab und braucht trotzdem eine JS-Änderung (401 ist nicht `ok`, aber die Seite
  meldet nichts). Als Verbesserung nach dem Umschalten notieren.

## Folgen

- Bis zum ersten Online-Besuch nach dem Umschalten bedient der alte Worker gecachte Django-Seiten;
  offline ist das harmlos (gleiche Inhalte), online holt „erst Netz“ sofort Rust.
- Antworten, die offline gegeben werden, während schon Rust läuft, landen über denselben Vertrag.

## Rückweg

Zurück auf Django: dessen `/sw.js` (`karteikarten-v3`) unterscheidet sich byteweise vom Rust-Worker,
wird installiert und löscht den Rust-Cache. Die Warteschlange in IndexedDB bleibt erhalten, weil das
Schema gleich ist.
