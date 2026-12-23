"""Startet die zu prüfende Anwendung lokal gegen eine Wegwerf-Datenbank.

**Die einzige Stelle, die weiß, dass die Anwendung heute Django ist.** Eine andere Fassung ersetzt
``starten`` (oder wird mit ``KK_BASIS_URL``/``KK_DATENBANK_URL`` von außen gestartet); Schritte
und Szenarien bleiben, wie sie sind.

Die Anwendung läuft wie im Betrieb unter gunicorn mit ``DEBUG=False``, mit gesammelter Statik
(Manifest-Speicher wie im Image). Die Umgebung des Aufrufers wird bereinigt. Datenbank, Import-,
Archiv- und Sicherungsordner liegen in einem Wegwerf-Verzeichnis.
"""

from __future__ import annotations

import os
import socket
import subprocess
import sys
import time
import urllib.error
import urllib.request
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

from .testdaten import GEHEIMNIS

WURZEL = Path(__file__).resolve().parents[3]

#: Präfixe, die aus der Umgebung des Aufrufers nie durchschlagen dürfen.
_FREMD = (
    "DJANGO_",
    "KARTEIKARTEN_",
    "KK_SZENARIO",
    "SECRET_KEY",
    "DEBUG",
    "ALLOWED_HOSTS",
    "CSRF_",
)


def freier_port() -> int:
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


@contextmanager
def starten(verzeichnis: Path) -> Iterator[tuple[str, str]]:
    """Gibt ``(Basis-URL, Datenbank-URL)`` zurück; die Anwendung läuft, solange der Block läuft."""
    env = {k: v for k, v in os.environ.items() if not k.startswith(_FREMD)}
    port = freier_port()
    einstellungen = Path(__file__).parent / "django_einstellungen"
    env |= {
        "DJANGO_SETTINGS_MODULE": "django_einstellungen.szenario",
        "PYTHONPATH": os.pathsep.join([str(WURZEL / "src"), str(einstellungen.parent)]),
        "NO_PROXY": "127.0.0.1,localhost",
        "DEBUG": "False",
        "SECRET_KEY": GEHEIMNIS,
        "ALLOWED_HOSTS": "127.0.0.1,localhost",
        "KK_SZENARIO_VERZEICHNIS": str(verzeichnis),
        "KARTEIKARTEN_IMPORT_DIR": str(verzeichnis / "import"),
        "KARTEIKARTEN_ARCHIVE_DIR": str(verzeichnis / "archiv"),
        "KARTEIKARTEN_BACKUP_DIR": str(verzeichnis / "sicherung"),
        "KARTEIKARTEN_IMPORT_INTERVAL": "3600",
    }
    pfad = verzeichnis / "db.sqlite3"
    protokoll = verzeichnis / "anwendung.log"
    with protokoll.open("w") as log:
        for befehl in (
            ["migrate", "--noinput", "-v0"],
            ["collectstatic", "--noinput", "-v0"],
        ):
            subprocess.run(
                [sys.executable, str(WURZEL / "manage.py"), *befehl],
                cwd=WURZEL, env=env, stdout=log, stderr=log, check=True,
            )  # fmt: skip
        prozess = subprocess.Popen(
            [
                sys.executable, "-m", "gunicorn", "config.wsgi:application",
                "--bind", f"127.0.0.1:{port}", "--workers", "1", "--timeout", "60",
                "--pythonpath", str(WURZEL / "src"),
            ],
            cwd=WURZEL, env=env, stdout=log, stderr=log,
        )  # fmt: skip
        try:
            url = f"http://127.0.0.1:{port}"
            _warten(url, prozess, protokoll)
            yield url, f"sqlite:///{pfad}"
        finally:
            prozess.terminate()
            prozess.wait(timeout=15)


def _warten(url: str, prozess: subprocess.Popen[bytes], protokoll: Path) -> None:
    ende = time.monotonic() + 60
    while time.monotonic() < ende and prozess.poll() is None:
        try:
            urllib.request.urlopen(f"{url}/health/", timeout=2)  # noqa: S310
            return
        except urllib.error.HTTPError:
            return  # läuft; der Zustand ist Sache der Szenarien
        except OSError:
            time.sleep(0.1)
    raise RuntimeError(f"Anwendung startet nicht:\n{protokoll.read_text()[-3000:]}")
