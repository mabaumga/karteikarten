# Übernahme- und Rückweg-Probe an einer Kopie (Plan, Audit Frage 12)

Stand 24.12.2026 (KK-26, umgesetzt in Welle 6 KK-37). **Synthetisch geprobt** mit
`rust/scripts/uebernahme_probe.py` (Schritte 0 bis 4 grün, Ergebnis in `messwerte.md`); offen sind die
Probe an der Borg-Kopie und die PWA-Probe (Schritt 5).
Vorbild: FinanceHub `rust/docs/uebernahme-probe.md` (Postgres); hier mit SQLite nach ADR 0001.

## Grundsätze

- **Nie Produktionszugriff** für die Probe. Die Probe kennt keine Adresse des Unraid-Servers.
- **Daten:** zuerst nur die **synthetische Saat** der HTTP-Szenarien (`tests/bdd/http/testdaten.py`,
  Wegwerfwerte). Eine Kopie der echten Datei ist freigegeben (Frage 10 in
  `vorarbeit.md`, entschieden 24.12.2026), gezogen aus der Borg-Sicherung `karteikarten`, nicht vom laufenden Container.
- Die echte Kopie enthält **Konten und Lernstände von Kindern**: nur lokal in einem Wegwerf-Ordner
  außerhalb des Repos, nie in Dateien, Tickets, PRs oder Logs übernehmen; Ergebnis nur als Zahlen
  (Tabellen, Zeilen, Unterschiede); Kopie und Belege nach der Probe löschen.
- **Nie zwei Schreiber:** Das Skript startet eine Fassung nur, wenn die andere nicht antwortet und
  ihr Port frei ist; jede Fassung bekommt eine **eigene Kopie** der Datei, wenn beide schreiben.

## Ablauf

```mermaid
flowchart LR
    S[Saat per migrate + SQL<br/>oder freigegebene Kopie] --> K0[kopie0.sqlite3]
    K0 --> L1[Django liest: Sollwert]
    L1 --> L2[Django aus, Rust liest dieselbe Datei]
    L2 --> RW[Rust aus, Django wieder an: Rückweg]
    K0 --> KD[kopie_d]
    K0 --> KR[kopie_r]
    KD --> WD[Django schreibt den Plan]
    KR --> WR[Rust schreibt denselben Plan]
    WD --> V[Antworten und jede Zeile vergleichen]
    WR --> V
```

| Schritt | Wie | Prüfung |
|---|---|---|
| 0 Stand | `manage.py migrate` auf leerer Datei, Saat per SQL; bei echter Kopie `sqlite3 <borg-kopie> ".backup kopie0.sqlite3"` | `manage.py migrate --check` (Schema = Checkout) |
| 1 Django liest | alle GET-Routen aus `rollen.feature` je Rolle (anonym, Lernender, Mitarbeiter), dazu `api/sync/pull` je Konto | Status und Inhalt als Sollwert; Datei danach unverändert (Prüfsumme je Tabelle) |
| 2 Rust liest | Django gestoppt, Rust startet auf derselben Datei, dieselben Aufrufe | Status gleich, JSON gleich, HTML nach Normalisierung gleich (Version, CSRF-Token, Zeitstempel ausgeblendet); Django-Tabellen unverändert; `rs_sitzung` angelegt |
| 3 Rückweg | Rust gestoppt, Django startet erneut | Lesung wie in Schritt 1; `django_session` unverändert; `rs_`-Tabellen stören nicht |
| 4 Schreiben | `kopie_d` und `kopie_r` als Dateikopien von `kopie0`; Plan aus Schritt 1 (je Konto Antworten in jedem Modus, Kartenauswahl, Übungsset anlegen/ändern/löschen, Profil, Blockauswahl, Sync-Push; als Mitarbeiter Block, Karte, Buch, Kapitel, Benutzer anlegen/ändern/löschen, CSV-Import, abgewiesene Eingaben) | Antworten gleich; **jede Zeile jeder Tabelle** beider Kopien gleich, Zeitstempel als „wie in kopie0“ oder „neu“ |
| 5 PWA | Browser mit installierter PWA gegen Django, offline Antworten geben, Django aus, Rust an, online gehen | neuer Worker aktiv, alter Cache gelöscht, Warteschlange hochgeladen (nach Neuanmeldung), keine Antwort verloren (KK-38) |
| 6 Messen | Messwerte wie `messwerte.md` für beide Fassungen gegen dieselbe Saat | Spalte Rust füllen |

Ausgenommen vom Zeilenvergleich: `rs_`-Tabellen, `django_session`, `auth_user.last_login` (Zeitpunkt),
`auth_user.password` nur bewertet (gleiches Format, andere Salze bei neu gesetzten Kennwörtern).
Sicherungsdateien aus `/admin-backup/` werden nur nach Namen und Größe verglichen.

## Rückweg in Betrieb (nach dem Umschalten)

1. Rust-Container stoppen (`docker compose down` im Projekt `Karteikarten` auf Unraid).
2. Compose-Datei wieder auf das letzte Django-Image stellen, `up -d`. Django arbeitet auf derselben
   Datei weiter; Änderungen aus der Rust-Zeit bleiben erhalten, weil Rust das Django-Schema schreibt.
3. Ist die Datei beschädigt: letzte Borg-Sicherung vor dem Umschalten zurücklegen (Verlust der
   Änderungen seit dem Umschalten). Deshalb unmittelbar vor dem Umschalten eine Sicherung auslösen
   und ihren Namen notieren.
4. Alle melden sich erneut an; der Django-Worker ersetzt den Rust-Worker (ADR 0003).

## Ausschluss gleichzeitigen Schreibens im Betrieb

- Ein Compose-Dienst `karteikarten` mit einem Volume `data/`; umgeschaltet wird durch Wechsel des
  Images, nicht durch einen zweiten Dienst.
- Der Import-Scheduler der Django-Fassung läuft im Webprozess und endet mit ihm. Die Rust-Fassung hat
  keinen Scheduler (KK-18, entschieden 24.12.2026): Lerninhalte kommen per Upload, es gibt keinen
  zweiten Schreiber außerhalb des Webprozesses.
- Prüfung nach dem Umschalten: `docker ps` zeigt genau einen Container mit dem Volume `data/`.

## Offen

- ~~Skript~~: `rust/scripts/uebernahme_probe.py` (Aufruf mit der venv der Django-Fassung, `TMPDIR` für
  das Wegwerf-Verzeichnis). Make-Ziel kommt mit dem Umschalt-PR (Wurzel-`Makefile`, `betrieb.md`).
  Schritt 1 liest zweimal, weil das erste Lesen Lernstände anlegt (Widerspruch Nr. 5); `auth_user`
  ist beim Lesen ausgenommen (`last_login` der Anmeldung), `sqlite_sequence` wird verglichen.
- `--kopie` ist angelegt, aber gesperrt: Die Probe sucht die Namen der Saat (`lena`, `Mathe` …); für
  eine echte Kopie müssen Konten und Blöcke aus der Datei gewählt werden, ohne Inhalte auszugeben.
- Echte Kopie aus der Borg-Sicherung: freigegeben (Frage 10, entschieden 24.12.2026, Marc: ja); gezogen
  wird sie erst in Welle 6, nicht in der Vorarbeit.
