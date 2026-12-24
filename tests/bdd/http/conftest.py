"""Instanz, Saat und gemeinsame Schritte der HTTP-Szenarien.

Hier steht bewusst nichts aus Django: Dieselben Schritte sollen unverändert gegen eine andere
Fassung laufen. Anleitung und Variablen (``KK_*``): ``docs/http-szenarien.md``.

In Pfaden, Texten, Formularwerten und JSON werden Platzhalter ersetzt:
``{block:Name}`` → Nummer des Lernblocks, ``{karte:Begriff}`` → Nummer der Karte,
``{test:Name}`` → Nummer des Tests, ``{konto:Name}`` → Nummer des Kontos, ``{buch:Name}`` und
``{kapitel:Name}`` entsprechend, ``{kennwort}`` → Kennwort der angelegten Konten.
"""

from __future__ import annotations

import os
import re
from collections.abc import Iterator
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any
from urllib.parse import urlsplit

import pytest
from pytest_bdd import given, parsers, then, when

from . import instanz
from .client import Antwort, Sitzung
from .testdaten import KENNWORT, SqlTestdaten, oeffnen


def pytest_bdd_apply_tag(tag: str, function: Any) -> bool | None:
    """``@befund``: Das Szenario beschreibt das Soll, die Anwendung verhält sich heute anders.

    Es zählt als erwarteter Fehlschlag. Sobald eine Fassung das Soll erfüllt, meldet pytest
    „XPASS“ und das Etikett kann weg.
    """
    if tag != "befund":
        return None
    pytest.mark.xfail(reason="Befund, siehe docs/http-szenarien.md", strict=False)(
        function
    )
    return True


# --- Instanz ----------------------------------------------------------------------------------


@dataclass
class Instanz:
    url: str
    datenbank: str


@pytest.fixture(scope="session")
def anwendung(tmp_path_factory: pytest.TempPathFactory) -> Iterator[Instanz]:
    """Ohne ``KK_BASIS_URL`` startet eine eigene Instanz gegen eine Wegwerf-Datenbank."""
    extern = os.environ.get("KK_BASIS_URL", "").rstrip("/")
    if not extern:
        verzeichnis: Path = tmp_path_factory.mktemp("karteikarten")
        with instanz.starten(verzeichnis) as (url, datenbank):
            yield Instanz(url, datenbank)
        return
    datenbank = os.environ.get("KK_DATENBANK_URL", "")
    if not datenbank:
        pytest.fail("KK_DATENBANK_URL fehlt: ohne Testdaten laufen keine Szenarien")
    lokal = urlsplit(extern).hostname in ("localhost", "127.0.0.1", "::1")
    if not lokal and os.environ.get("KK_WEGWERFINSTANZ") != "ja":
        pytest.fail(
            "Die Szenarien schreiben Testdaten. Eine nicht lokale Instanz braucht "
            "KK_WEGWERFINSTANZ=ja; nie eine echte Instanz verwenden."
        )
    yield Instanz(extern, datenbank)


@pytest.fixture
def basis_url(anwendung: Instanz) -> str:
    return anwendung.url


@pytest.fixture(autouse=True)
def leerer_bestand(anwendung: Instanz) -> None:
    """Jedes Szenario beginnt mit leeren Tabellen."""
    daten = oeffnen(anwendung.datenbank)
    daten.aufraeumen()
    daten.schliessen()


@pytest.fixture
def saat(anwendung: Instanz) -> Iterator[SqlTestdaten]:
    daten = oeffnen(anwendung.datenbank)
    yield daten
    daten.schliessen()


# --- Welt des Szenarios -----------------------------------------------------------------------


@dataclass
class Welt:
    """Was das Szenario angelegt hat, unter den Namen, die im Text stehen."""

    sitzung: Sitzung | None = None
    antwort: Antwort | None = None
    konto: dict[str, int] = field(default_factory=dict)
    block: dict[str, int] = field(default_factory=dict)
    karte: dict[str, int] = field(default_factory=dict)
    test: dict[str, int] = field(default_factory=dict)
    buch: dict[str, int] = field(default_factory=dict)
    kapitel: dict[str, int] = field(default_factory=dict)
    schulfach: dict[str, int] = field(default_factory=dict)
    stufe: dict[str, int] = field(default_factory=dict)

    def ersetzen(self, text: str) -> str:
        quellen: dict[str, dict[str, int]] = {
            "konto": self.konto,
            "block": self.block,
            "karte": self.karte,
            "test": self.test,
            "buch": self.buch,
            "kapitel": self.kapitel,
            "fach": self.schulfach,
            "klasse": self.stufe,
        }

        def wert(treffer: re.Match[str]) -> str:
            if treffer["art"] is None:
                return KENNWORT
            return str(quellen[treffer["art"]][treffer["name"]])

        muster = r"\{(?:(?P<art>konto|block|karte|test|buch|kapitel|fach|klasse):(?P<name>[^{}\"]+)|kennwort)\}"
        return re.sub(muster, wert, text)


@pytest.fixture
def welt(basis_url: str) -> Welt:
    return Welt(sitzung=Sitzung(basis_url))


def tabelle(datatable: list[list[str]]) -> list[dict[str, str]]:
    kopf, *zeilen = datatable
    return [dict(zip(kopf, zeile, strict=True)) for zeile in zeilen]


def _sitzung(welt: Welt) -> Sitzung:
    assert welt.sitzung is not None
    return welt.sitzung


def _felder(welt: Welt, datatable: list[list[str]]) -> dict[str, str | list[str]]:
    """Formularwerte; ``a | b`` in einer Zelle ergibt ein Feld mit mehreren Werten."""
    felder: dict[str, str | list[str]] = {}
    for zeile in datatable[1:]:
        wert = welt.ersetzen(zeile[1])
        felder[zeile[0]] = (
            [t.strip() for t in wert.split(" | ")] if " | " in wert else wert
        )
    return felder


def _token_holen(welt: Welt) -> None:
    """Ein POST braucht Cookie und Token: die Anmeldeseite liefert beides, auch angemeldet."""
    sitzung = _sitzung(welt)
    if not sitzung.csrf:
        sitzung.abrufen("/login/")


# --- Gegeben: Bestand -------------------------------------------------------------------------


def _konto(saat: SqlTestdaten, welt: Welt, name: str, **kwargs: Any) -> int:
    if name not in welt.konto:
        welt.konto[name] = saat.benutzer(name, **kwargs)
    return welt.konto[name]


@given(parsers.parse('es gibt das Konto "{name}"'))
def konto(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    _konto(saat, welt, name)


@given(parsers.parse('es gibt das Konto "{name}" als Mitarbeiter'))
def konto_mitarbeiter(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    _konto(saat, welt, name, staff=True)


@given(parsers.parse('es gibt das gesperrte Konto "{name}"'))
def konto_gesperrt(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    _konto(saat, welt, name, aktiv=False)


@given(parsers.parse('es gibt das Konto "{name}" mit Pflicht zum Kennwortwechsel'))
def konto_pflicht(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    _konto(saat, welt, name, muss_passwort_aendern=True)


@given(parsers.parse('es gibt das Schulfach "{name}"'))
def schulfach(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    welt.schulfach[name] = saat.schulfach(name)


@given(parsers.parse("es gibt die Jahrgangsstufe {stufe:d}"))
def jahrgangsstufe(saat: SqlTestdaten, welt: Welt, stufe: int) -> None:
    welt.stufe[str(stufe)] = saat.jahrgangsstufe(stufe)


@given(parsers.parse('es gibt das Buch "{name}"'))
def buch(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    welt.buch[name] = saat.buch(name)


@given(parsers.parse('es gibt das Buch "{name}" im Schulfach "{fach}"'))
def buch_im_fach(saat: SqlTestdaten, welt: Welt, name: str, fach: str) -> None:
    welt.buch[name] = saat.buch(name, schulfach_id=welt.schulfach[fach])


@given(parsers.parse('das Buch "{buch}" hat das Kapitel "{name}"'))
def kapitel(saat: SqlTestdaten, welt: Welt, buch: str, name: str) -> None:
    welt.kapitel[name] = saat.kapitel(welt.buch[buch], name)


@given(parsers.parse('es gibt den Lernblock "{name}"'))
def lernblock(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    welt.block[name] = saat.lernblock(name)


@given(parsers.parse('es gibt den beidseitigen Lernblock "{name}"'))
def lernblock_beidseitig(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    welt.block[name] = saat.lernblock(name, beidseitig=True)


@given(parsers.parse('es gibt den Lernblock "{name}" im Kapitel "{kapitel}"'))
def lernblock_im_kapitel(
    saat: SqlTestdaten, welt: Welt, name: str, kapitel: str
) -> None:
    welt.block[name] = saat.lernblock(name, kapitel_id=welt.kapitel[kapitel])


@given(parsers.parse('es gibt den Lernblock "{name}" im Schulfach "{fach}"'))
def lernblock_im_fach(saat: SqlTestdaten, welt: Welt, name: str, fach: str) -> None:
    welt.block[name] = saat.lernblock(name, schulfach_id=welt.schulfach[fach])


@given(parsers.parse('der Lernblock "{name}" enthält die Karten:'))
def karten(
    saat: SqlTestdaten, welt: Welt, name: str, datatable: list[list[str]]
) -> None:
    for zeile in tabelle(datatable):
        welt.karte[zeile["Begriff"]] = saat.karte(
            welt.block[name], zeile["Begriff"], zeile["Definition"]
        )


@given(parsers.parse('das Konto "{name}" hat den Lernblock "{block}" gewählt'))
def block_gewaehlt(saat: SqlTestdaten, welt: Welt, name: str, block: str) -> None:
    saat.zuordnung(welt.konto[name], welt.block[block])


@given(
    parsers.parse(
        'die Karte "{begriff}" steht für "{name}" in Stufe {stufe:d} und ist in {tage:d} Tagen fällig'
    )
)
def kartenstatus(
    saat: SqlTestdaten, welt: Welt, begriff: str, name: str, stufe: int, tage: int
) -> None:
    saat.kartenstatus(
        welt.konto[name], welt.karte[begriff], stufe=stufe, faellig_in_tagen=tage
    )


@given(
    parsers.parse('es gibt den Test "{name}" von "{konto}" mit den Karten "{liste}"')
)
def test_mit_karten(
    saat: SqlTestdaten, welt: Welt, name: str, konto: str, liste: str
) -> None:
    welt.test[name] = saat.test(welt.konto[konto], name)
    for begriff in liste.split(", "):
        saat.test_karte(welt.test[name], welt.karte[begriff])


@given(parsers.parse('es gibt den leeren Test "{name}" von "{konto}"'))
def test_leer(saat: SqlTestdaten, welt: Welt, name: str, konto: str) -> None:
    welt.test[name] = saat.test(welt.konto[konto], name)


# --- Gegeben: Anmeldung -----------------------------------------------------------------------


@given("ich bin nicht angemeldet")
def nicht_angemeldet(welt: Welt) -> None:
    """Verwirft Cookies und Token, auch eine schon aufgebaute Sitzung."""
    _sitzung(welt).cookies.clear()
    _sitzung(welt).csrf = ""


@given(parsers.parse('ich bin als "{name}" angemeldet'))
@when(parsers.parse('ich bin als "{name}" angemeldet'))
def als_lernender(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    """Sitzung per SQL (schnell); die Anmeldung über das Formular prüfen eigene Szenarien."""
    _sitzung(welt).cookies["sessionid"] = saat.benutzer_sitzung(
        _konto(saat, welt, name)
    )


@given(parsers.parse('ich bin als Mitarbeiter "{name}" angemeldet'))
def als_mitarbeiter(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    _sitzung(welt).cookies["sessionid"] = saat.benutzer_sitzung(
        _konto(saat, welt, name, staff=True)
    )


# --- Wenn: Aufrufe ----------------------------------------------------------------------------


@when(parsers.parse('ich "{pfad}" abrufe'))
def abrufen(welt: Welt, pfad: str) -> None:
    welt.antwort = _sitzung(welt).abrufen(welt.ersetzen(pfad))


@when(parsers.parse('ich "{pfad}" per {methode:w} aufrufe'))
def aufrufen(welt: Welt, pfad: str, methode: str) -> None:
    welt.antwort = _sitzung(welt).anfrage(methode, welt.ersetzen(pfad))


@when(parsers.parse('ich "{pfad}" per {methode:w} mit Token aufrufe'))
def aufrufen_mit_token(welt: Welt, pfad: str, methode: str) -> None:
    _token_holen(welt)
    sitzung = _sitzung(welt)
    welt.antwort = sitzung.anfrage(
        methode, welt.ersetzen(pfad), formular={"csrfmiddlewaretoken": sitzung.csrf}
    )


@when(parsers.parse('ich an "{pfad}" sende:'))
def senden(welt: Welt, pfad: str, datatable: list[list[str]]) -> None:
    _token_holen(welt)
    welt.antwort = _sitzung(welt).absenden(
        welt.ersetzen(pfad), _felder(welt, datatable)
    )


@when(parsers.parse('ich an "{pfad}" ohne Eingaben sende'))
def senden_leer(welt: Welt, pfad: str) -> None:
    _token_holen(welt)
    welt.antwort = _sitzung(welt).absenden(welt.ersetzen(pfad), {})


@when(parsers.parse('ich auf "{seite}" das Formular an "{pfad}" absende:'))
def formular_von_seite(
    welt: Welt, seite: str, pfad: str, datatable: list[list[str]]
) -> None:
    sitzung = _sitzung(welt)
    sitzung.abrufen(welt.ersetzen(seite))
    welt.antwort = sitzung.absenden(welt.ersetzen(pfad), _felder(welt, datatable))


@when(parsers.parse('ich auf "{seite}" das Formular an "{pfad}" ohne Cookie absende'))
def formular_ohne_cookie(welt: Welt, seite: str, pfad: str) -> None:
    sitzung = _sitzung(welt)
    sitzung.abrufen(welt.ersetzen(seite))
    token = sitzung.csrf
    sitzung.cookies.clear()
    welt.antwort = sitzung.absenden(
        welt.ersetzen(pfad), {"csrfmiddlewaretoken": token, "username": "lena"}
    )


@when(parsers.parse('ich ohne CSRF-Token an "{pfad}" sende:'))
def ohne_token(welt: Welt, pfad: str, datatable: list[list[str]]) -> None:
    welt.antwort = _sitzung(welt).absenden(
        welt.ersetzen(pfad), _felder(welt, datatable), mit_token=False
    )


@when(parsers.parse('ich an "{pfad}" das JSON sende:'))
def json_senden(welt: Welt, pfad: str, docstring: str) -> None:
    _token_holen(welt)
    welt.antwort = _sitzung(welt).json_senden(
        welt.ersetzen(pfad), welt.ersetzen(docstring)
    )


@when(parsers.parse('ich ohne CSRF-Token an "{pfad}" das JSON sende:'))
def json_senden_ohne_token(welt: Welt, pfad: str, docstring: str) -> None:
    welt.antwort = _sitzung(welt).json_senden(
        welt.ersetzen(pfad), docstring, mit_token=False
    )


@when(parsers.parse('ich an "{pfad}" die Datei "{name}" hochlade:'))
def hochladen(welt: Welt, pfad: str, name: str, docstring: str) -> None:
    _token_holen(welt)
    welt.antwort = _sitzung(welt).hochladen(
        welt.ersetzen(pfad), {}, "csv_file", name, docstring.encode()
    )


@when(parsers.parse('ich an "{pfad}" die Datei "{name}" mit Kopfzeile hochlade:'))
def hochladen_mit_kopf(welt: Welt, pfad: str, name: str, docstring: str) -> None:
    _token_holen(welt)
    welt.antwort = _sitzung(welt).hochladen(
        welt.ersetzen(pfad), {"has_header": "on"}, "csv_file", name, docstring.encode()
    )


@when(parsers.parse('ich an "{pfad}" die Datei "{name}" in Latin-1 hochlade:'))
def hochladen_latin1(welt: Welt, pfad: str, name: str, docstring: str) -> None:
    _token_holen(welt)
    welt.antwort = _sitzung(welt).hochladen(
        welt.ersetzen(pfad), {}, "csv_file", name, docstring.encode("latin-1")
    )


@when(parsers.parse('ich an "{pfad}" ohne Datei hochlade'))
def hochladen_ohne(welt: Welt, pfad: str) -> None:
    _token_holen(welt)
    welt.antwort = _sitzung(welt).hochladen(
        welt.ersetzen(pfad), {}, "andere", "x.txt", b""
    )


# --- Dann: Antworten prüfen -------------------------------------------------------------------


def antwort(welt: Welt) -> Antwort:
    assert welt.antwort is not None
    return welt.antwort


@then(parsers.parse("antwortet der Dienst mit Status {status:d}"))
def status(welt: Welt, status: int) -> None:
    assert antwort(welt).status == status, (
        antwort(welt).status,
        antwort(welt).text[:300],
    )


@then(parsers.parse('der Dienst leitet nach "{ziel}" weiter'))
def weiterleitung(welt: Welt, ziel: str) -> None:
    assert antwort(welt).status == 302, (antwort(welt).status, antwort(welt).text[:300])
    ort = antwort(welt).ort
    pfad = urlsplit(ort).path + (
        f"?{urlsplit(ort).query}" if urlsplit(ort).query else ""
    )
    assert pfad == welt.ersetzen(ziel), ort


@then(parsers.parse('die Weiterleitung beginnt mit "{anfang}"'))
def weiterleitung_beginnt(welt: Welt, anfang: str) -> None:
    ort = urlsplit(antwort(welt).ort)
    assert (ort.path + ("?" + ort.query if ort.query else "")).startswith(
        welt.ersetzen(anfang)
    ), ort


@then(parsers.parse('die Antwort enthält den Text "{text}"'))
def text_enthalten(welt: Welt, text: str) -> None:
    assert welt.ersetzen(text) in antwort(welt).text, antwort(welt).text[:800]


@then(parsers.parse('die Antwort enthält den Text "{text}" nicht'))
def text_nicht_enthalten(welt: Welt, text: str) -> None:
    assert welt.ersetzen(text) not in antwort(welt).text


@then(parsers.parse('die Kopfzeile "{name}" enthält "{teil}"'))
def kopfzeile_enthaelt(welt: Welt, name: str, teil: str) -> None:
    assert teil in antwort(welt).kopf.get(name.lower(), ""), antwort(welt).kopf


@then(parsers.parse('die Kopfzeile "{name}" ist "{erwartet}"'))
def kopfzeile_ist(welt: Welt, name: str, erwartet: str) -> None:
    assert antwort(welt).kopf.get(name.lower()) == erwartet, antwort(welt).kopf


@then(parsers.parse('die Antwort hat keine Kopfzeile "{name}"'))
def keine_kopfzeile(welt: Welt, name: str) -> None:
    assert name.lower() not in antwort(welt).kopf, antwort(welt).kopf


def feld(welt: Welt, pfad: str) -> Any:
    """``checks.datenbank.status`` aus der JSON-Antwort."""
    wert: Any = antwort(welt).json()
    for teil in pfad.split("."):
        wert = wert[int(teil)] if isinstance(wert, list) else wert[teil]
    return wert


@then(parsers.parse('das Feld "{pfad}" ist "{erwartet}"'))
def feld_ist(welt: Welt, pfad: str, erwartet: str) -> None:
    assert str(feld(welt, pfad)) == welt.ersetzen(erwartet), feld(welt, pfad)


@then(parsers.parse('das Feld "{pfad}" hat {anzahl:d} Einträge'))
def feld_anzahl(welt: Welt, pfad: str, anzahl: int) -> None:
    assert len(feld(welt, pfad)) == anzahl, feld(welt, pfad)


@then(parsers.parse('das Feld "{pfad}" beginnt mit "{anfang}"'))
def feld_beginnt(welt: Welt, pfad: str, anfang: str) -> None:
    assert str(feld(welt, pfad)).startswith(anfang), feld(welt, pfad)


# --- Dann: Bestand in der Datenbank -------------------------------------------------------------


def _zahl(saat: SqlTestdaten, tabelle: str) -> int:
    return saat.abfragen(f"SELECT COUNT(*) FROM {tabelle}")[0][0]  # noqa: S608


@then(parsers.parse("es gibt {anzahl:d} Lernblöcke"))
def bloecke_zahl(saat: SqlTestdaten, anzahl: int) -> None:
    assert _zahl(saat, "karteikarten_lernblock") == anzahl


@then(parsers.parse("es gibt {anzahl:d} Karten"))
def karten_zahl(saat: SqlTestdaten, anzahl: int) -> None:
    assert _zahl(saat, "karteikarten_karteikarte") == anzahl


@then(parsers.parse("es gibt {anzahl:d} Konten"))
def konten_zahl(saat: SqlTestdaten, anzahl: int) -> None:
    assert _zahl(saat, "auth_user") == anzahl


@then(parsers.parse("es gibt {anzahl:d} Tests"))
def tests_zahl(saat: SqlTestdaten, anzahl: int) -> None:
    assert _zahl(saat, "karteikarten_test") == anzahl


@then(parsers.parse("es gibt {anzahl:d} Bücher"))
def buecher_zahl(saat: SqlTestdaten, anzahl: int) -> None:
    assert _zahl(saat, "karteikarten_lehrwerk") == anzahl


@then(parsers.parse("es gibt {anzahl:d} Kapitel"))
def kapitel_zahl(saat: SqlTestdaten, anzahl: int) -> None:
    assert _zahl(saat, "karteikarten_lehrwerkunit") == anzahl


@then(parsers.parse('der Lernblock "{name}" hat in der Datenbank {anzahl:d} Karten'))
def karten_im_block(saat: SqlTestdaten, name: str, anzahl: int) -> None:
    zeilen = saat.abfragen(
        "SELECT COUNT(k.id) FROM karteikarten_lernblock b LEFT JOIN karteikarten_karteikarte k "
        "ON k.lernblock_id = b.id WHERE b.name = ?",
        (name,),
    )
    assert zeilen == [(anzahl,)], zeilen


@then(parsers.parse('der Lernblock "{name}" hat keine Beschreibung und ist {richtung}'))
@then(
    parsers.parse(
        'der Lernblock "{name}" hat die Beschreibung "{text}" und ist {richtung}'
    )
)
def block_felder(saat: SqlTestdaten, name: str, richtung: str, text: str = "") -> None:
    zeilen = saat.abfragen(
        "SELECT beschreibung, bidirektional FROM karteikarten_lernblock WHERE name = ?",
        (name,),
    )
    assert zeilen == [(text, 1 if richtung == "beidseitig" else 0)], zeilen


@then(parsers.parse('die Karte "{begriff}" hat die Definition "{definition}"'))
def karte_definition(saat: SqlTestdaten, begriff: str, definition: str) -> None:
    zeilen = saat.abfragen(
        "SELECT definition FROM karteikarten_karteikarte WHERE begriff = ?", (begriff,)
    )
    assert zeilen == [(definition,)], zeilen


@then(parsers.parse('das Konto "{name}" hat {anzahl:d} gewählte Lernblöcke'))
def gewaehlte_bloecke(saat: SqlTestdaten, name: str, anzahl: int) -> None:
    zeilen = saat.abfragen(
        "SELECT COUNT(*) FROM karteikarten_benutzerlernblock z JOIN auth_user u ON u.id = z.benutzer_id "
        "WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(anzahl,)], zeilen


@then(parsers.parse('der Lernblock "{block}" ist für "{name}" gewählt'))
def block_ist_gewaehlt(saat: SqlTestdaten, block: str, name: str) -> None:
    zeilen = saat.abfragen(
        "SELECT COUNT(*) FROM karteikarten_benutzerlernblock z JOIN auth_user u ON u.id = z.benutzer_id "
        "JOIN karteikarten_lernblock b ON b.id = z.lernblock_id WHERE u.username = ? AND b.name = ?",
        (name, block),
    )
    assert zeilen == [(1,)], zeilen


@then(parsers.parse('die Karte "{begriff}" steht für "{name}" in Stufe {stufe:d}'))
def karte_stufe(saat: SqlTestdaten, begriff: str, name: str, stufe: int) -> None:
    zeilen = saat.abfragen(
        "SELECT s.fach FROM karteikarten_benutzerkartestatus s JOIN auth_user u ON u.id = s.benutzer_id "
        "JOIN karteikarten_karteikarte k ON k.id = s.karte_id WHERE u.username = ? AND k.begriff = ?",
        (name, begriff),
    )
    assert zeilen == [(stufe,)], zeilen


@then(
    parsers.parse(
        'die Karte "{begriff}" steht für "{name}" in Stufe {stufe:d} und ist in {tage:d} Tagen fällig'
    )
)
def karte_stufe_faellig(
    saat: SqlTestdaten, begriff: str, name: str, stufe: int, tage: int
) -> None:
    from datetime import date, timedelta

    zeilen = saat.abfragen(
        "SELECT s.fach, s.naechste_wiederholung FROM karteikarten_benutzerkartestatus s "
        "JOIN auth_user u ON u.id = s.benutzer_id "
        "JOIN karteikarten_karteikarte k ON k.id = s.karte_id WHERE u.username = ? AND k.begriff = ?",
        (name, begriff),
    )
    assert zeilen == [(stufe, (date.today() + timedelta(days=tage)).isoformat())], (
        zeilen
    )


@then(parsers.parse('es gibt für "{name}" keinen Kartenstatus zur Karte "{begriff}"'))
def kein_kartenstatus(saat: SqlTestdaten, name: str, begriff: str) -> None:
    zeilen = saat.abfragen(
        "SELECT COUNT(*) FROM karteikarten_benutzerkartestatus s JOIN auth_user u ON u.id = s.benutzer_id "
        "JOIN karteikarten_karteikarte k ON k.id = s.karte_id WHERE u.username = ? AND k.begriff = ?",
        (name, begriff),
    )
    assert zeilen == [(0,)], zeilen


@then(
    parsers.parse(
        'es gibt {anzahl:d} Lernergebnisse für "{name}", davon {richtig:d} richtige'
    )
)
def lernergebnisse(saat: SqlTestdaten, anzahl: int, name: str, richtig: int) -> None:
    zeilen = saat.abfragen(
        "SELECT COUNT(*), COALESCE(SUM(l.richtig), 0) FROM karteikarten_lernergebnis l "
        "JOIN auth_user u ON u.id = l.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(anzahl, richtig)], zeilen


@then(parsers.parse('das letzte Lernergebnis von "{name}" hat den Modus "{modus}"'))
def lernergebnis_modus(saat: SqlTestdaten, name: str, modus: str) -> None:
    zeilen = saat.abfragen(
        "SELECT l.modus FROM karteikarten_lernergebnis l JOIN auth_user u ON u.id = l.benutzer_id "
        "WHERE u.username = ? ORDER BY l.id DESC LIMIT 1",
        (name,),
    )
    assert zeilen == [(modus,)], zeilen


@then(
    parsers.parse(
        'die Statistik von "{name}" zählt {gelernt:d} gelernte und {richtig:d} richtige Antworten'
    )
)
def statistik(saat: SqlTestdaten, name: str, gelernt: int, richtig: int) -> None:
    zeilen = saat.abfragen(
        "SELECT s.gesamt_gelernt, s.gesamt_richtig FROM karteikarten_benutzerstatistik s "
        "JOIN auth_user u ON u.id = s.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(gelernt, richtig)], zeilen


@then(parsers.parse('die Statistik von "{name}" hat die Serie {serie:d}'))
def serie(saat: SqlTestdaten, name: str, serie: int) -> None:
    zeilen = saat.abfragen(
        "SELECT s.streak FROM karteikarten_benutzerstatistik s "
        "JOIN auth_user u ON u.id = s.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(serie,)], zeilen


@then(
    parsers.parse(
        'die Tagesstatistik von "{name}" zählt {gelernt:d} gelernte, {richtig:d} richtige und {falsch:d} falsche'
    )
)
def tagesstatistik(
    saat: SqlTestdaten, name: str, gelernt: int, richtig: int, falsch: int
) -> None:
    zeilen = saat.abfragen(
        "SELECT COALESCE(SUM(t.gelernt),0), COALESCE(SUM(t.richtig),0), COALESCE(SUM(t.falsch),0) "
        "FROM karteikarten_tagesstatistik t JOIN auth_user u ON u.id = t.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(gelernt, richtig, falsch)], zeilen


@then(parsers.parse('der bevorzugte Modus von "{name}" ist "{modus}"'))
def bevorzugter_modus(saat: SqlTestdaten, name: str, modus: str) -> None:
    zeilen = saat.abfragen(
        "SELECT s.bevorzugter_modus FROM karteikarten_benutzerstatistik s "
        "JOIN auth_user u ON u.id = s.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(modus,)], zeilen


@then(parsers.parse('das Konto "{name}" ist Mitarbeiter'))
def ist_mitarbeiter(saat: SqlTestdaten, name: str) -> None:
    assert saat.abfragen(
        "SELECT is_staff FROM auth_user WHERE username = ?", (name,)
    ) == [(1,)]


@then(parsers.parse('das Konto "{name}" ist kein Mitarbeiter'))
def ist_kein_mitarbeiter(saat: SqlTestdaten, name: str) -> None:
    assert saat.abfragen(
        "SELECT is_staff FROM auth_user WHERE username = ?", (name,)
    ) == [(0,)]


@then(parsers.parse('das Konto "{name}" ist gesperrt'))
def ist_gesperrt(saat: SqlTestdaten, name: str) -> None:
    assert saat.abfragen(
        "SELECT is_active FROM auth_user WHERE username = ?", (name,)
    ) == [(0,)]


@then(parsers.parse('das Konto "{name}" muss das Kennwort ändern'))
def muss_aendern(saat: SqlTestdaten, name: str) -> None:
    zeilen = saat.abfragen(
        "SELECT s.muss_passwort_aendern FROM karteikarten_benutzerstatistik s "
        "JOIN auth_user u ON u.id = s.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(1,)], zeilen


@then(parsers.parse('das Konto "{name}" muss das Kennwort nicht ändern'))
def muss_nicht_aendern(saat: SqlTestdaten, name: str) -> None:
    zeilen = saat.abfragen(
        "SELECT s.muss_passwort_aendern FROM karteikarten_benutzerstatistik s "
        "JOIN auth_user u ON u.id = s.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(0,)], zeilen


@then(
    parsers.parse(
        'das Kennwort des Kontos "{name}" ist in der Datenbank als "{verfahren}" gespeichert'
    )
)
def kennwort_format(saat: SqlTestdaten, name: str, verfahren: str) -> None:
    zeilen = saat.abfragen("SELECT password FROM auth_user WHERE username = ?", (name,))
    assert zeilen and zeilen[0][0].startswith(f"{verfahren}$"), zeilen
    assert "neues-kennwort" not in zeilen[0][0]


@then(parsers.parse('der Test "{name}" von "{konto}" enthält {anzahl:d} Karten'))
def test_karten(saat: SqlTestdaten, name: str, konto: str, anzahl: int) -> None:
    zeilen = saat.abfragen(
        "SELECT COUNT(tk.id) FROM karteikarten_test t JOIN auth_user u ON u.id = t.benutzer_id "
        "LEFT JOIN karteikarten_test_karten tk ON tk.test_id = t.id WHERE t.name = ? AND u.username = ?",
        (name, konto),
    )
    assert zeilen == [(anzahl,)], zeilen


@then(parsers.parse('der Test "{name}" von "{konto}" hat die Beschreibung "{text}"'))
def test_beschreibung(saat: SqlTestdaten, name: str, konto: str, text: str) -> None:
    zeilen = saat.abfragen(
        "SELECT t.beschreibung FROM karteikarten_test t JOIN auth_user u ON u.id = t.benutzer_id "
        "WHERE t.name = ? AND u.username = ?",
        (name, konto),
    )
    assert zeilen == [(text,)], zeilen


@then(
    parsers.parse(
        'das Buch "{name}" hat in der Datenbank den Band "{band}" und den Verlag "{verlag}"'
    )
)
def buch_felder(saat: SqlTestdaten, name: str, band: str, verlag: str) -> None:
    zeilen = saat.abfragen(
        "SELECT band, verlag FROM karteikarten_lehrwerk WHERE name = ?", (name,)
    )
    assert zeilen == [(band, verlag)], zeilen


@then(
    parsers.parse(
        'das Kapitel "{name}" hat in der Datenbank die Reihenfolge {nummer:d}'
    )
)
def kapitel_reihenfolge(saat: SqlTestdaten, name: str, nummer: int) -> None:
    zeilen = saat.abfragen(
        "SELECT reihenfolge FROM karteikarten_lehrwerkunit WHERE name = ?", (name,)
    )
    assert zeilen == [(nummer,)], zeilen


@given(parsers.parse('ich habe den Modus "{modus}" gewählt'))
def modus_gewaehlt(saat: SqlTestdaten, welt: Welt, modus: str) -> None:
    saat.abfragen(
        "UPDATE karteikarten_benutzerstatistik SET bevorzugter_modus = ?", (modus,)
    )


@given(parsers.parse('das Konto "{name}" hat keine anderen gewählten Blöcke'))
def keine_anderen_bloecke(saat: SqlTestdaten, welt: Welt, name: str) -> None:
    saat.abfragen(
        "DELETE FROM karteikarten_benutzerlernblock WHERE benutzer_id = ? AND lernblock_id != ?",
        (welt.konto[name], welt.block["Brüche"]),
    )


@then(parsers.parse('das Konto "{name}" heißt "{vorname}" "{nachname}"'))
def konto_name(saat: SqlTestdaten, name: str, vorname: str, nachname: str) -> None:
    zeilen = saat.abfragen(
        "SELECT first_name, last_name FROM auth_user WHERE username = ?", (name,)
    )
    assert zeilen == [(vorname, nachname)], zeilen


@given(parsers.parse("ich habe die Jahrgangsstufe {stufe:d} vorgewählt"))
def stufe_vorgewaehlt(saat: SqlTestdaten, welt: Welt, stufe: int) -> None:
    saat.abfragen(
        "UPDATE karteikarten_benutzerstatistik SET bevorzugte_jahrgangsstufe_id = ?",
        (welt.stufe[str(stufe)],),
    )


@then(parsers.parse('die bevorzugte Jahrgangsstufe von "{name}" ist {stufe_id}'))
def bevorzugte_stufe(saat: SqlTestdaten, welt: Welt, name: str, stufe_id: str) -> None:
    zeilen = saat.abfragen(
        "SELECT s.bevorzugte_jahrgangsstufe_id FROM karteikarten_benutzerstatistik s "
        "JOIN auth_user u ON u.id = s.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(int(welt.ersetzen(stufe_id)),)], zeilen


@then(parsers.parse('das Konto "{name}" hat keine bevorzugte Jahrgangsstufe'))
def keine_bevorzugte_stufe(saat: SqlTestdaten, name: str) -> None:
    zeilen = saat.abfragen(
        "SELECT s.bevorzugte_jahrgangsstufe_id FROM karteikarten_benutzerstatistik s "
        "JOIN auth_user u ON u.id = s.benutzer_id WHERE u.username = ?",
        (name,),
    )
    assert zeilen == [(None,)], zeilen


@when("ich die erste Sicherung herunterlade")
def erste_sicherung(welt: Welt) -> None:
    """Der Name der Datei steht im Link der Sicherungsseite."""
    sitzung = _sitzung(welt)
    liste = sitzung.abrufen("/admin-backup/")
    treffer = re.search(r'href="(/admin-backup/download/[^"]+)"', liste.text)
    assert treffer, liste.text[-1500:]
    welt.antwort = sitzung.abrufen(treffer[1])
