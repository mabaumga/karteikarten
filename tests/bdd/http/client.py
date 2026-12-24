"""Kleiner HTTP-Client der Szenarien: Cookies, kein Weiterleiten, Formulare.

Nur Standardbibliothek. Er kennt weder Django noch den Dienst: ein Sitzungsbehälter, der Cookies
merkt, und eine Antwort mit Status, Kopfzeilen und Text. Weiterleitungen folgt er nie, damit
Szenarien sie prüfen können.
"""

from __future__ import annotations

import http.client
import json

#: Name des versteckten CSRF-Formularfeldes (Django: ``csrfmiddlewaretoken``). Eine andere Fassung
#: setzt ``STP_CSRF_FELD``.
import os
import re
from dataclasses import dataclass, field
from urllib.parse import urlencode, urlsplit

CSRF_FELD = os.environ.get("STP_CSRF_FELD", "csrfmiddlewaretoken")


@dataclass
class Antwort:
    status: int
    kopf: dict[str, str]
    koerper: bytes
    cookies_neu: list[str] = field(default_factory=list)

    @property
    def text(self) -> str:
        return self.koerper.decode("utf-8", errors="replace")

    def json(self) -> object:
        return json.loads(self.koerper)

    @property
    def ort(self) -> str:
        return self.kopf.get("location", "")


class Sitzung:
    """Merkt Cookies (je Name der letzte Wert) und das zuletzt gesehene CSRF-Token."""

    def __init__(self, basis_url: str) -> None:
        teile = urlsplit(basis_url)
        self.host = teile.hostname or "127.0.0.1"
        self.port = teile.port or 80
        self.cookies: dict[str, str] = {}
        self.csrf: str = ""

    def anfrage(
        self,
        methode: str,
        pfad: str,
        *,
        formular: dict[str, str | list[str]] | None = None,
        rumpf: bytes | None = None,
        kopf: dict[str, str] | None = None,
    ) -> Antwort:
        kopfzeilen = {
            "Host": f"{self.host}:{self.port}",
            "Accept": "*/*",
            **(kopf or {}),
        }
        if self.cookies:
            kopfzeilen["Cookie"] = "; ".join(
                f"{k}={v}" for k, v in self.cookies.items()
            )
        daten = rumpf
        if formular is not None:
            daten = urlencode(formular, doseq=True).encode()
            kopfzeilen["Content-Type"] = "application/x-www-form-urlencoded"
        verbindung = http.client.HTTPConnection(self.host, self.port, timeout=60)
        try:
            verbindung.request(methode, pfad, body=daten, headers=kopfzeilen)
            roh = verbindung.getresponse()
            koerper = roh.read()
            kopf_antwort = {k.lower(): v for k, v in roh.getheaders()}
            neu = [v for k, v in roh.getheaders() if k.lower() == "set-cookie"]
            status = roh.status
        finally:
            verbindung.close()
        for cookie in neu:
            name, _, rest = cookie.partition("=")
            wert = rest.split(";", 1)[0]
            if (
                "max-age=0" in cookie.lower()
                or "expires=thu, 01 jan 1970" in cookie.lower()
            ):
                self.cookies.pop(name, None)
            else:
                self.cookies[name] = wert
        antwort = Antwort(status, kopf_antwort, koerper, neu)
        if "text/html" in kopf_antwort.get("content-type", ""):
            treffer = re.search(
                rf'name="{re.escape(CSRF_FELD)}"\s+value="([^"]+)"', antwort.text
            ) or re.search(
                rf'value="([^"]+)"\s+name="{re.escape(CSRF_FELD)}"', antwort.text
            )
            if treffer:
                self.csrf = treffer[1]
        return antwort

    def abrufen(self, pfad: str) -> Antwort:
        return self.anfrage("GET", pfad)

    def absenden(
        self,
        pfad: str,
        felder: dict[str, str | list[str]],
        *,
        mit_token: bool = True,
        referer: str = "",
    ) -> Antwort:
        daten = dict(felder)
        if mit_token and self.csrf:
            daten.setdefault(CSRF_FELD, self.csrf)
        kopf = {"Referer": referer} if referer else None
        return self.anfrage("POST", pfad, formular=daten, kopf=kopf)

    def json_senden(
        self, pfad: str, nutzlast: str, *, mit_token: bool = True
    ) -> Antwort:
        """POST mit JSON-Rumpf; das CSRF-Token geht als Kopfzeile mit."""
        kopf = {"Content-Type": "application/json"}
        if mit_token and self.csrf:
            kopf["X-CSRFToken"] = self.csrf
        return self.anfrage("POST", pfad, rumpf=nutzlast.encode(), kopf=kopf)

    def hochladen(
        self,
        pfad: str,
        felder: dict[str, str],
        datei_feld: str,
        dateiname: str,
        inhalt: bytes,
    ) -> Antwort:
        """POST als multipart/form-data mit einer Datei."""
        grenze = "----szenario7d4a1c"
        teile: list[bytes] = []
        daten = dict(felder)
        if self.csrf:
            daten.setdefault(CSRF_FELD, self.csrf)
        for name, wert in daten.items():
            teile.append(
                f'--{grenze}\r\nContent-Disposition: form-data; name="{name}"\r\n\r\n{wert}\r\n'.encode()
            )
        teile.append(
            (
                f'--{grenze}\r\nContent-Disposition: form-data; name="{datei_feld}"; '
                f'filename="{dateiname}"\r\nContent-Type: text/csv\r\n\r\n'
            ).encode()
            + inhalt
            + b"\r\n"
        )
        teile.append(f"--{grenze}--\r\n".encode())
        return self.anfrage(
            "POST",
            pfad,
            rumpf=b"".join(teile),
            kopf={"Content-Type": f"multipart/form-data; boundary={grenze}"},
        )
