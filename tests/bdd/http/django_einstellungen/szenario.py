"""Einstellungen NUR für die Instanz der HTTP-Szenarien (Wegwerf-Pfade statt ``data/``).

Liegt bewusst in einem Unterordner: ``test_ohne_django.py`` prüft die Module der Szenarien
selbst, nicht die Einstellungen, die die Instanz an Django übergibt. Die Anwendung bleibt
unverändert; nur Datenbank und Statik zeigen auf das Wegwerf-Verzeichnis.
"""

import os
from pathlib import Path

from config.settings import *  # noqa: F403

_wurzel = Path(os.environ["KK_SZENARIO_VERZEICHNIS"])
DATABASES = {
    "default": {
        "ENGINE": "django.db.backends.sqlite3",
        "NAME": _wurzel / "db.sqlite3",
    }
}
STATIC_ROOT = _wurzel / "static"
