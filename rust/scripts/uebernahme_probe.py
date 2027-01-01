"""Übernahme- und Rückweg-Probe an einer Wegwerf-Kopie (rust/docs/uebernahme-probe.md, KK-37).

Nur synthetische Saat (``tests/bdd/http/testdaten.py``) oder eine mit ``--kopie`` übergebene
SQLite-Datei, die schon lokal liegt; die Probe kennt keine Adresse eines Servers. Alles liegt in
einem Wegwerf-Verzeichnis (``TMPDIR``), das am Ende gelöscht wird. Ausgegeben werden nur Zahlen und
Pfade, nie Inhalte.

Schritte (je mit Prüfung, Exit 1 beim ersten Unterschied):

0. Stand: ``manage.py migrate`` auf leerer Datei, Saat per SQL; Abzug ``kopie0``.
1. Django liest alle GET-Routen aus ``rollen.feature`` je Rolle (anonym, Lernende, Mitarbeiter)
   und ``api/sync/pull/``: Sollwert (Status, Ziel der Weiterleitung, JSON).
2. Django aus, Rust auf derselben Datei: dieselben Aufrufe, gleiche Antworten; die Sitzung aus
   Django gilt in Rust nicht (einmalige Neuanmeldung); Django-Tabellen unverändert durch das Lesen.
3. Rückweg: Rust aus, Django wieder an: dieselben Antworten, die alte Django-Sitzung gilt noch,
   ``rs_``-Tabellen stören nicht.
4. Schreiben: ``kopie_d`` und ``kopie_r`` aus ``kopie0``; derselbe Plan gegen Django bzw. Rust;
   Antworten gleich, jede Zeile jeder Django-Tabelle gleich (Zeitpunkte und Salze ausgenommen).

Aufruf (aus der Wurzel, mit der venv der Django-Fassung):
    .venv/bin/python rust/scripts/uebernahme_probe.py [--kopie pfad.sqlite3]
"""

from __future__ import annotations

import argparse
import contextlib
import hashlib
import json
import os
import re
import shutil
import sqlite3
import subprocess
import sys
import tempfile
import time
import urllib.request
from collections.abc import Iterator
from pathlib import Path

WURZEL = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(WURZEL))

from tests.bdd.http import instanz  # noqa: E402
from tests.bdd.http.client import Antwort, Sitzung  # noqa: E402
from tests.bdd.http.testdaten import KENNWORT, SqlTestdaten  # noqa: E402

#: Vom Zeilenvergleich ausgenommen (uebernahme-probe.md).
AUSGENOMMEN_TABELLEN = ("rs_", "django_session", "sqlite_stat")
#: Nur mit synthetischer Saat: Zeilen bei Unterschieden zeigen (nie mit einer echten Kopie).
ZEIGEN = False
ZEITPUNKT = re.compile(r"^\d{4}-\d{2}-\d{2}[ T]\d{2}:\d{2}:\d{2}")


def melden(text: str) -> None:
    print(text, flush=True)


def scheitern(text: str) -> None:
    print(f"PROBE FEHLGESCHLAGEN: {text}", flush=True)
    raise SystemExit(1)


# --- Saat -------------------------------------------------------------------------------------


def saeen(url: str) -> dict[str, int]:
    """Die Namen aus ``rollen.feature`` und etwas mehr Lernstand; Werte sind Wegwerfwerte."""
    s = SqlTestdaten(url)
    ids: dict[str, int] = {}
    ids["konto:lena"] = s.benutzer("lena")
    ids["konto:tom"] = s.benutzer("tom")
    ids["konto:chef"] = s.benutzer("chef", staff=True)
    s.schulfach("Englisch")
    ids["buch:Green Line"] = s.buch("Green Line")
    ids["kapitel:Unit 1"] = s.kapitel(ids["buch:Green Line"], "Unit 1")
    ids["block:Mathe"] = s.lernblock("Mathe")
    ids["block:Vokabeln"] = s.lernblock("Vokabeln", beidseitig=True)
    karten = {}
    for begriff, definition in (
        ("eins", "one"),
        ("zwei", "two"),
        ("drei", "three"),
        ("vier", "four"),
    ):
        karten[begriff] = s.karte(ids["block:Mathe"], begriff, definition)
    for begriff, definition in (("Haus", "house"), ("Hund", "dog"), ("Katze", "cat")):
        karten[begriff] = s.karte(ids["block:Vokabeln"], begriff, definition)
    ids["karte:eins"] = karten["eins"]
    ids["karte:Haus"] = karten["Haus"]
    for konto in ("konto:lena", "konto:tom"):
        s.zuordnung(ids[konto], ids["block:Mathe"])
        s.zuordnung(ids[konto], ids["block:Vokabeln"])
    s.kartenstatus(ids["konto:lena"], karten["eins"], stufe=3, faellig_in_tagen=-1)
    s.kartenstatus(ids["konto:lena"], karten["zwei"], stufe=2, faellig_in_tagen=4)
    ids["test:Klausur"] = s.test(ids["konto:lena"], "Klausur")
    for begriff in ("eins", "zwei"):
        s.test_karte(ids["test:Klausur"], karten[begriff])
    s.schliessen()
    return ids


def pfade(ids: dict[str, int]) -> list[str]:
    """GET-Pfade der beiden Anonym-Tabellen in ``rollen.feature`` (Seiten und Verwaltung)."""
    text = (WURZEL / "features/http/rollen.feature").read_text(encoding="utf-8")
    teil = text.split("Szenariogrundriss: Anonyme werden bei Aktionen per POST")[0]
    gefunden = re.findall(r"^\s*\|\s*(/[^|\s]*)\s*\|", teil, re.MULTILINE)
    ersetzt = [
        re.sub(r"\{([a-z]+:[^}]+)\}", lambda t: str(ids[t[1]]), p) for p in gefunden
    ]
    return sorted(set(ersetzt)) + ["/api/sync/pull/", "/system", "/health/"]


# --- Fassungen starten ------------------------------------------------------------------------


@contextlib.contextmanager
def django(verzeichnis: Path) -> Iterator[str]:
    with instanz.starten(verzeichnis) as (url, _datenbank):
        yield url


def rust_programm() -> Path:
    ziel = Path(os.environ.get("CARGO_TARGET_DIR", WURZEL / "rust/target"))
    subprocess.run(
        ["cargo", "build", "--quiet", "--manifest-path", str(WURZEL / "rust/Cargo.toml"), "-p", "karteikarten"],
        check=True,
    )  # fmt: skip
    return ziel / "debug/karteikarten"


@contextlib.contextmanager
def rust(programm: Path, verzeichnis: Path) -> Iterator[str]:
    port = instanz.freier_port()
    env = {
        "PATH": os.environ.get("PATH", ""),
        "HOME": os.environ.get("HOME", ""),
        "KK_DATENBANK_URL": f"sqlite://{verzeichnis / 'db.sqlite3'}",
        "KK_ADRESSE": f"127.0.0.1:{port}",
        "KK_HINTER_PROXY": "nein",
        "KK_GEHEIMNIS": "probe-geheimnis-wegwerf",
        "KK_KENNWORT_RUNDEN": "1000",
    }
    log = (verzeichnis / "rust.log").open("w")
    prozess = subprocess.Popen([str(programm)], env=env, stdout=log, stderr=log)
    url = f"http://127.0.0.1:{port}"
    try:
        ende = time.monotonic() + 30
        while True:
            try:
                urllib.request.urlopen(f"{url}/health/", timeout=1)  # noqa: S310
                break
            except OSError:
                if prozess.poll() is not None or time.monotonic() > ende:
                    scheitern("Rust startet nicht (rust.log im Wegwerf-Verzeichnis)")
                time.sleep(0.1)
        yield url
    finally:
        prozess.terminate()
        prozess.wait(timeout=15)
        log.close()


def frei(url: str) -> bool:
    try:
        urllib.request.urlopen(f"{url}/health/", timeout=1)  # noqa: S310
    except OSError:
        return True
    return False


# --- Lesen und Vergleichen --------------------------------------------------------------------


def anmelden(url: str, name: str) -> Sitzung:
    s = Sitzung(url)
    s.abrufen("/login/")
    r = s.absenden("/login/", {"username": name, "password": KENNWORT})
    if r.status != 302:
        scheitern(f"Anmeldung {name} an {url}: {r.status}")
    return s


def kern(r: Antwort) -> tuple[object, ...]:
    """Was zwischen den Fassungen gleich sein muss: Status, Ziel, JSON (ohne Zeitstempel)."""
    art = r.kopf.get("content-type", "")
    inhalt: object = None
    if "json" in art:
        inhalt = r.json()
        if isinstance(inhalt, dict):
            # `degraded_details` ergänzt der Health-Vertrag von chassis-web rust-v0.2.0 (Widerspruch
            # Nr. 30, zusätzlich, kein Monitor liest ihn); Zeit und Version sind je Fassung anders.
            inhalt = {
                k: v
                for k, v in inhalt.items()
                if k not in ("timestamp", "version", "degraded_details")
            }
    return (r.status, r.ort.split("?")[0] if r.ort else "", inhalt)


def lesen(
    url: str, liste: list[str], *, ausnahmen: tuple[str, ...] = ()
) -> dict[str, tuple[object, ...]]:
    sitzungen = {
        "anonym": Sitzung(url),
        "lena": anmelden(url, "lena"),
        "chef": anmelden(url, "chef"),
    }
    ergebnis = {}
    for rolle, s in sitzungen.items():
        for p in liste:
            if p in ausnahmen:
                continue
            ergebnis[f"{rolle} {p}"] = kern(s.abrufen(p))
    return ergebnis


def vergleichen(soll: dict, ist: dict, was: str) -> int:
    unterschiede = [k for k in soll if k in ist and soll[k] != ist[k]]
    for k in unterschiede[:10]:
        melden(
            f"  Unterschied {was}: {k}: {str(soll[k])[:300]} gegen {str(ist[k])[:300]}"
        )
    return len(unterschiede)


def tabellen(datei: Path) -> dict[str, list[tuple[object, ...]]]:
    db = sqlite3.connect(datei)
    namen = [
        n
        for (n,) in db.execute(
            "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"
        )
        if not n.startswith(AUSGENOMMEN_TABELLEN)
    ]
    inhalt = {n: db.execute(f"SELECT * FROM {n} ORDER BY 1").fetchall() for n in namen}  # noqa: S608
    # Zähler der Ids gehören dazu (sonst fiele eine verbrauchte Nummer erst beim nächsten Anlegen
    # auf), ohne die der eigenen rs_-Tabellen.
    if "sqlite_sequence" in inhalt:
        inhalt["sqlite_sequence"] = [
            z for z in inhalt["sqlite_sequence"] if not str(z[0]).startswith("rs_")
        ]
    db.close()
    return inhalt


def pruefsumme(datei: Path, *, ohne: tuple[str, ...] = ()) -> dict[str, str]:
    """Je Django-Tabelle eine Prüfsumme; ``ohne``: Tabellen, die Lesen bekanntlich schreibt."""
    return {
        n: hashlib.sha256(repr(z).encode()).hexdigest()
        for n, z in tabellen(datei).items()
        if n not in ohne
    }


def zeilen_vergleichen(d: Path, r: Path, null: Path) -> int:
    """Jede Zeile jeder Tabelle; Zeitpunkte zählen gleich, wenn beide neu sind (≠ kopie0)."""
    td, tr, t0 = tabellen(d), tabellen(r), tabellen(null)
    unterschiede = 0
    for name in sorted(set(td) | set(tr)):
        a, b = td.get(name, []), tr.get(name, [])
        alt = set(map(repr, t0.get(name, [])))
        if len(a) != len(b):
            melden(f"  {name}: {len(a)} Zeilen Django, {len(b)} Zeilen Rust")
            unterschiede += 1
            continue
        for za, zb in zip(a, b, strict=True):
            if za == zb:
                continue
            gleich = all(
                x == y
                or (
                    isinstance(x, str)
                    and isinstance(y, str)
                    and ZEITPUNKT.match(x)
                    and ZEITPUNKT.match(y)
                )
                or (
                    isinstance(x, str)
                    and isinstance(y, str)
                    and x.startswith("pbkdf2_sha256$")
                    and y.startswith("pbkdf2_sha256$")
                )
                for x, y in zip(za, zb, strict=True)
            )
            if not gleich:
                unterschiede += 1
                spalten = [
                    i for i, (x, y) in enumerate(zip(za, zb, strict=True)) if x != y
                ]
                melden(
                    f"  {name}: Zeile mit Schlüssel {za[0]} weicht in Spalte(n) {spalten} ab"
                )
                if ZEIGEN:
                    melden(f"    Django {za}\n    Rust   {zb}")
            elif repr(za) in alt:
                pass
    return unterschiede


# --- Schreibplan ------------------------------------------------------------------------------


def schreiben(url: str, ids: dict[str, int]) -> list[tuple[object, ...]]:
    """Derselbe Plan für beide Fassungen; Rückgabe: Kern jeder Antwort."""
    aus: list[tuple[object, ...]] = []
    lena = anmelden(url, "lena")
    lena.abrufen(
        "/mehr/"
    )  # Formular mit frischem Token (Django dreht das CSRF-Geheimnis beim Anmelden)
    haus, eins = ids["karte:Haus"], ids["karte:eins"]
    for felder in (
        {"richtig": "true", "modus": "klassisch"},
        {"richtig": "false"},
        {"richtig": "true", "modus": "multiple_choice"},
    ):
        aus.append(kern(lena.absenden(f"/api/karte/{haus}/antwort/", felder)))
    aus.append(
        kern(
            lena.json_senden(
                "/api/sync/push/",
                json.dumps(
                    {
                        "type": "antwort",
                        "karte_id": eins,
                        "richtig": True,
                        "modus": "klassisch",
                    }
                ),
            )
        )
    )
    aus.append(
        kern(
            lena.absenden(
                "/profil/",
                {
                    "first_name": "Lena",
                    "last_name": "Probe",
                    "bevorzugter_modus": "tippen",
                },
            )
        )
    )
    aus.append(kern(lena.absenden("/tests/neu/", {"name": "Probe-Set"})))
    chef = anmelden(url, "chef")
    chef.abrufen("/mehr/")
    aus.append(
        kern(
            chef.absenden(
                "/lernblock/neu/",
                {
                    "name": "Geometrie",
                    "beschreibung": "Dreiecke",
                    "bidirektional": "on",
                },
            )
        )
    )
    aus.append(
        kern(
            chef.absenden(
                f"/lernblock/{ids['block:Vokabeln']}/karten/neu/",
                {"begriff": "Maus", "definition": "mouse"},
            )
        )
    )
    aus.append(
        kern(
            chef.absenden(
                f"/lernblock/{ids['block:Mathe']}/bearbeiten/",
                {"name": "Rechnen", "beschreibung": "Grundlagen"},
            )
        )
    )
    aus.append(kern(chef.absenden("/buecher/neu/", {"name": "Access", "band": "3"})))
    aus.append(
        kern(
            chef.absenden(
                f"/buecher/{ids['buch:Green Line']}/kapitel/neu/",
                {"name": "Unit 2", "reihenfolge": "2"},
            )
        )
    )
    aus.append(kern(chef.absenden("/lernblock/neu/", {"name": ""})))  # abgewiesen
    return aus


# --- Ablauf -----------------------------------------------------------------------------------


def main() -> int:
    argumente = argparse.ArgumentParser()
    argumente.add_argument(
        "--kopie", type=Path, help="lokale SQLite-Datei statt der Saat (wird kopiert)"
    )
    a = argumente.parse_args()

    arbeit = Path(tempfile.mkdtemp(prefix="kk-probe-"))
    try:
        return ablauf(arbeit, a.kopie)
    finally:
        shutil.rmtree(arbeit, ignore_errors=True)


def ablauf(arbeit: Path, kopie: Path | None) -> int:
    programm = rust_programm()
    v = arbeit / "lesen"
    v.mkdir()
    datei = v / "db.sqlite3"
    # 0. Stand
    with django(v) as url:
        if kopie is None:
            ids = saeen(f"sqlite:///{datei}")
            quelle = "synthetische Saat"
            global ZEIGEN  # noqa: PLW0603
            ZEIGEN = True
        else:
            scheitern(
                "--kopie: Namen der Saat fehlen in einer echten Kopie; erst nach Freigabe ausbauen"
            )
        null = arbeit / "kopie0.sqlite3"
        db = sqlite3.connect(datei)
        db.execute(f"VACUUM INTO '{null}'")
        db.close()
        liste = pfade(ids)
        melden(
            f"0 Stand: {quelle}, {len(tabellen(null))} Tabellen, {len(liste)} Pfade je Rolle"
        )
        # 1. Django liest (zweimal: das erste Lesen legt Lernstände an, Widerspruch Nr. 5)
        lesen(url, liste)
        soll = lesen(url, liste)
        alte_sitzung = anmelden(url, "lena")
        vorher = pruefsumme(datei, ohne=("auth_user",))
    melden(f"1 Django liest: {len(soll)} Antworten als Sollwert")
    if not frei(url):
        scheitern("Django antwortet nach dem Stoppen noch")

    # 2. Rust liest dieselbe Datei
    with rust(programm, v) as url_r:
        neu = Sitzung(url_r)
        neu.cookies = dict(alte_sitzung.cookies)
        r = neu.abrufen("/")
        if r.status != 302 or not r.ort.startswith("/login/"):
            scheitern(
                f"Django-Sitzung gilt in Rust ({r.status}); erwartet: Neuanmeldung"
            )
        ist = lesen(url_r, liste, ausnahmen=("/system",))
        nachher = pruefsumme(datei, ohne=("auth_user",))
    n = vergleichen(soll, ist, "Rust gegen Django")
    geaendert = [t for t in vorher if vorher[t] != nachher.get(t)]
    melden(
        f"2 Rust liest: {len(ist)} Antworten, {n} Unterschiede, Django-Tabellen geändert: {geaendert or 'keine'}; Django-Sitzung ungültig (Neuanmeldung)"
    )
    if n or geaendert:
        scheitern("Rust liest anders als Django")

    # 3. Rückweg
    with django(v) as url_d:
        zurueck = lesen(url_d, liste)
        alt = Sitzung(url_d)
        alt.cookies = dict(alte_sitzung.cookies)
        if alt.abrufen("/").status != 200:
            scheitern("alte Django-Sitzung gilt nach dem Rückweg nicht mehr")
        rs = [
            n
            for (n,) in sqlite3.connect(datei).execute(
                "SELECT name FROM sqlite_master WHERE name LIKE 'rs_%'"
            )
        ]
    n = vergleichen(soll, zurueck, "Rückweg gegen vorher")
    melden(
        f"3 Rückweg: {len(zurueck)} Antworten, {n} Unterschiede, alte Django-Sitzung gültig, rs_-Tabellen {rs} stören nicht"
    )
    if n:
        scheitern("Django liest nach dem Rückweg anders")

    # 4. Schreiben an zwei Kopien
    ergebnisse = {}
    for fassung in ("django", "rust"):
        k = arbeit / f"schreiben_{fassung}"
        k.mkdir()
        shutil.copy(null, k / "db.sqlite3")
        if fassung == "django":
            with django(k) as url_s:
                ergebnisse[fassung] = schreiben(url_s, ids)
        else:
            with rust(programm, k) as url_s:
                ergebnisse[fassung] = schreiben(url_s, ids)
    d, r_ = ergebnisse["django"], ergebnisse["rust"]
    antworten = sum(1 for x, y in zip(d, r_, strict=True) if x != y)
    for i, (x, y) in enumerate(zip(d, r_, strict=True)):
        if x != y:
            melden(f"  Schritt {i}: Django {x[:2]}, Rust {y[:2]}")
    zeilen = zeilen_vergleichen(
        arbeit / "schreiben_django/db.sqlite3",
        arbeit / "schreiben_rust/db.sqlite3",
        null,
    )
    melden(
        f"4 Schreiben: {len(d)} Schritte, {antworten} Antworten verschieden, {zeilen} Zeilen verschieden"
    )
    if antworten or zeilen:
        scheitern("Schreiben weicht ab")
    melden("Probe bestanden (Wegwerf-Verzeichnis wird gelöscht)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
