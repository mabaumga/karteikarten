"""Saat-Schicht der HTTP-Szenarien: synthetische Daten direkt per SQL, ohne Django.

Die Schritte kennen nur die Methoden dieser Klasse. Sie ist austauschbar: ``KK_SAAT=modul:Klasse``
setzt eine andere Implementierung ein (Konstruktor mit Datenbank-URL, dieselben Methoden), etwa
wenn eine Neufassung ein anderes Schema bekommt.

Die Tabellen legt ``manage.py migrate`` an; befüllt wird nur per SQL. **Die Daten bleiben liegen:
nur Wegwerf-Datenbanken, nie Produktion.** Die Datenbank-URL ist ``sqlite:///pfad``.
"""

from __future__ import annotations

import base64
import hashlib
import hmac
import importlib
import json
import os
import secrets
import sqlite3
import time
import zlib
from datetime import UTC, date, datetime, timedelta
from functools import lru_cache
from typing import Any

#: Kennwort aller angelegten Konten.
KENNWORT = os.environ.get("KK_KENNWORT", "Szenario-Kennwort-4711")
_RUNDEN = 100_000

#: Schlüssel der Anwendung (Umgebung der Instanz, nur für die Szenarien).
GEHEIMNIS = "szenario-schluessel-nur-fuer-tests"
_SALZ_SITZUNG = "django.contrib.sessions.SessionStore"
_BASIS62 = "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"

#: Tabellen in der Reihenfolge, in der sie zwischen den Szenarien geleert werden (Fremdschlüssel).
_TABELLEN = (
    "karteikarten_test_karten",
    "karteikarten_test",
    "karteikarten_lernergebnis",
    "karteikarten_tagesstatistik",
    "karteikarten_benutzerkartestatus",
    "karteikarten_benutzerlernblock",
    "karteikarten_benutzerstatistik",
    "karteikarten_globalestatistik",
    "karteikarten_importlog",
    "karteikarten_karteikarte",
    "karteikarten_lernblock",
    "karteikarten_lehrwerkunit",
    "karteikarten_lehrwerk",
    "karteikarten_jahrgangsstufe",
    "karteikarten_schulfach",
    "django_session",
    "django_admin_log",
    "auth_user",
)


@lru_cache
def kennwort_hash(kennwort: str) -> str:
    """Hash im Format ``pbkdf2_sha256$Runden$Salz$Hash``."""
    salz = secrets.token_hex(12)
    roh = hashlib.pbkdf2_hmac("sha256", kennwort.encode(), salz.encode(), _RUNDEN)
    return f"pbkdf2_sha256${_RUNDEN}${salz}${base64.b64encode(roh).decode()}"


def oeffnen(url: str) -> SqlTestdaten:
    """Die Saat für diese Datenbank; ``KK_SAAT`` tauscht die Implementierung aus."""
    pfad = os.environ.get("KK_SAAT")
    if not pfad:
        return SqlTestdaten(url)
    modul, _, klasse = pfad.partition(":")
    return getattr(importlib.import_module(modul), klasse)(url)


class SqlTestdaten:
    """Schreibt in die Datenbank, auf der die geprüfte Anwendung arbeitet."""

    __test__ = False

    def __init__(self, url: str) -> None:
        self._db = sqlite3.connect(
            url.removeprefix("sqlite:///"), isolation_level=None, timeout=30
        )

    def schliessen(self) -> None:
        self._db.close()

    # --- SQL -----------------------------------------------------------------------------

    def abfragen(self, sql: str, werte: tuple[Any, ...] = ()) -> list[tuple[Any, ...]]:
        zeiger = self._db.cursor()
        zeiger.execute(sql, werte)
        zeilen = zeiger.fetchall() if zeiger.description else []
        zeiger.close()
        return [tuple(z) for z in zeilen]

    def _einfuegen(self, tabelle: str, **werte: Any) -> int:
        spalten = ", ".join(f'"{s}"' for s in werte)
        marken = ", ".join("?" for _ in werte)
        sql = f"INSERT INTO {tabelle} ({spalten}) VALUES ({marken}) RETURNING id"  # noqa: S608
        return self.abfragen(sql, tuple(self._wert(w) for w in werte.values()))[0][0]

    def _wert(self, wert: Any) -> Any:
        if isinstance(wert, datetime):
            return self._zeit(wert)
        if isinstance(wert, date):
            return wert.isoformat()
        return wert

    def _zeit(self, wert: datetime | None = None) -> str:
        return (
            (wert or datetime.now(UTC))
            .astimezone(UTC)
            .replace(tzinfo=None)
            .isoformat(sep=" ")
        )

    # --- Leeren --------------------------------------------------------------------------

    def aufraeumen(self) -> None:
        for tabelle in _TABELLEN:
            self.abfragen(f"DELETE FROM {tabelle}")  # noqa: S608

    # --- Konten --------------------------------------------------------------------------

    def benutzer(
        self,
        name: str,
        *,
        staff: bool = False,
        aktiv: bool = True,
        muss_passwort_aendern: bool = False,
        kennwort: str = KENNWORT,
    ) -> int:
        """Konto (Django: ``auth_user``) samt Benutzerstatistik."""
        ident = self._einfuegen(
            "auth_user",
            password=kennwort_hash(kennwort),
            is_superuser=False,
            username=name,
            first_name="",
            last_name="",
            email=f"{name}@example.org",
            is_staff=staff,
            is_active=aktiv,
            date_joined=datetime.now(UTC),
        )
        self.statistik(ident, muss_passwort_aendern=muss_passwort_aendern)
        return ident

    def statistik(
        self, benutzer_id: int, *, muss_passwort_aendern: bool = False
    ) -> int:
        return self._einfuegen(
            "karteikarten_benutzerstatistik",
            benutzer_id=benutzer_id,
            muss_passwort_aendern=muss_passwort_aendern,
            letzter_lerntag=None,
            streak=0,
            gesamt_gelernt=0,
            gesamt_richtig=0,
            bevorzugter_modus="klassisch",
            bevorzugte_jahrgangsstufe_id=None,
        )

    def benutzer_id(self, name: str) -> int:
        return self.abfragen("SELECT id FROM auth_user WHERE username = ?", (name,))[0][
            0
        ]

    # --- Lerninhalt ----------------------------------------------------------------------

    def schulfach(self, name: str) -> int:
        return self._einfuegen("karteikarten_schulfach", name=name, beschreibung="")

    def jahrgangsstufe(self, stufe: int) -> int:
        return self._einfuegen(
            "karteikarten_jahrgangsstufe", stufe=stufe, bezeichnung=f"{stufe}. Klasse"
        )

    def buch(
        self, name: str, *, band: str = "", schulfach_id: int | None = None
    ) -> int:
        return self._einfuegen(
            "karteikarten_lehrwerk",
            name=name,
            band=band,
            verlag="",
            sprachen="[]",
            erstellt_am=datetime.now(UTC),
            jahrgangsstufe_id=None,
            schulfach_id=schulfach_id,
        )

    def kapitel(self, buch_id: int, name: str, *, reihenfolge: int = 1) -> int:
        return self._einfuegen(
            "karteikarten_lehrwerkunit",
            name=name,
            beschreibung="",
            reihenfolge=reihenfolge,
            lehrwerk_id=buch_id,
        )

    def lernblock(
        self,
        name: str,
        *,
        beidseitig: bool = False,
        kapitel_id: int | None = None,
        schulfach_id: int | None = None,
    ) -> int:
        jetzt = datetime.now(UTC)
        return self._einfuegen(
            "karteikarten_lernblock",
            name=name,
            beschreibung="",
            bidirektional=beidseitig,
            thema="",
            lehrbuch="",
            feld_konfiguration="{}",
            import_quelle="",
            import_hash="",
            erstellt_am=jetzt,
            aktualisiert_am=jetzt,
            jahrgangsstufe_id=None,
            schulfach_id=schulfach_id,
            lehrwerk_unit_id=kapitel_id,
        )

    def karte(self, block_id: int, begriff: str, definition: str) -> int:
        jetzt = datetime.now(UTC)
        return self._einfuegen(
            "karteikarten_karteikarte",
            lernblock_id=block_id,
            begriff=begriff,
            definition=definition,
            beispiele="",
            beispiel_json="{}",
            zusatz_label="",
            zusatz_wert="",
            zusatz_json="{}",
            tags="[]",
            seite="",
            fach=1,
            naechste_wiederholung=date.today(),
            erstellt_am=jetzt,
            aktualisiert_am=jetzt,
        )

    def zuordnung(self, benutzer_id: int, block_id: int) -> int:
        return self._einfuegen(
            "karteikarten_benutzerlernblock",
            benutzer_id=benutzer_id,
            lernblock_id=block_id,
            hinzugefuegt_am=datetime.now(UTC),
        )

    def kartenstatus(
        self, benutzer_id: int, karte_id: int, *, stufe: int, faellig_in_tagen: int
    ) -> int:
        return self._einfuegen(
            "karteikarten_benutzerkartestatus",
            benutzer_id=benutzer_id,
            karte_id=karte_id,
            fach=stufe,
            naechste_wiederholung=date.today() + timedelta(days=faellig_in_tagen),
        )

    def test(self, benutzer_id: int, name: str) -> int:
        jetzt = datetime.now(UTC)
        return self._einfuegen(
            "karteikarten_test",
            benutzer_id=benutzer_id,
            name=name,
            beschreibung="",
            erstellt_am=jetzt,
            aktualisiert_am=jetzt,
        )

    def test_karte(self, test_id: int, karte_id: int) -> int:
        return self._einfuegen(
            "karteikarten_test_karten", test_id=test_id, karteikarte_id=karte_id
        )

    # --- Sitzungen -----------------------------------------------------------------------

    def sitzung(
        self, daten: dict[str, Any], *, gueltig: timedelta = timedelta(hours=1)
    ) -> str:
        """Legt eine Sitzung per SQL an und gibt den Wert des Sitzungs-Cookies zurück.

        Das Format (signiert, JSON, komprimiert) ist das der Django-Sitzung; eine andere Fassung
        bringt über ``KK_SAAT`` ihr eigenes mit.
        """
        schluessel = secrets.token_hex(16)
        self.abfragen(
            "INSERT INTO django_session (session_key, session_data, expire_date) VALUES (?, ?, ?)",
            (schluessel, _signieren(daten), self._zeit(datetime.now(UTC) + gueltig)),
        )
        return schluessel

    def benutzer_sitzung(self, benutzer_id: int) -> str:
        """Sitzung eines Kontos (mit dem Prüfwert, der an seinem Kennwort-Hash hängt)."""
        hash_ = self.abfragen(
            "SELECT password FROM auth_user WHERE id = ?", (benutzer_id,)
        )[0][0]
        schluessel = hashlib.sha256(
            f"django.contrib.auth.models.AbstractBaseUser.get_session_auth_hash{GEHEIMNIS}".encode()
        ).digest()
        pruefwert = hmac.new(schluessel, hash_.encode(), hashlib.sha256).hexdigest()
        return self.sitzung(
            {
                "_auth_user_id": str(benutzer_id),
                "_auth_user_backend": "django.contrib.auth.backends.ModelBackend",
                "_auth_user_hash": pruefwert,
            }
        )


def _b64(roh: bytes) -> str:
    return base64.urlsafe_b64encode(roh).decode().rstrip("=")


def _basis62(zahl: int) -> str:
    ziffern = ""
    while zahl:
        zahl, rest = divmod(zahl, 62)
        ziffern = _BASIS62[rest] + ziffern
    return ziffern or "0"


def _signieren(daten: dict[str, Any]) -> str:
    """Wie ``django.core.signing.dumps(..., compress=True)`` mit dem Sitzungs-Salz."""
    roh = json.dumps(daten, separators=(",", ":")).encode()
    gepackt = zlib.compress(roh)
    nutzlast = "." + _b64(gepackt) if len(gepackt) < len(roh) - 1 else _b64(roh)
    wert = f"{nutzlast}:{_basis62(int(time.time()))}"
    haus = hashlib.sha256(f"{_SALZ_SITZUNG}signer{GEHEIMNIS}".encode()).digest()
    unterschrift = _b64(hmac.new(haus, wert.encode(), hashlib.sha256).digest())
    return f"{wert}:{unterschrift}"
