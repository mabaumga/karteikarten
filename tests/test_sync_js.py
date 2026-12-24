"""KK-38: sync.js im Gate pruefen (node --test ueber tests/js/).

Das Verhalten der Offline-Warteschlange liegt nur im JavaScript; Django-Tests sehen es
nicht. Fehlt `node`, schlaegt der Test fehl statt still uebersprungen zu werden.
"""

import shutil
import subprocess
from pathlib import Path

JS_TESTS = Path(__file__).parent / "js"


def test_sync_js_behaelt_antworten_bei_umleitung_zur_anmeldung():
    node = shutil.which("node")
    assert node, "node fehlt: die JS-Tests unter tests/js/ brauchen Node.js (>= 20)"
    ergebnis = subprocess.run(  # noqa: S603 - fester Aufruf, keine Fremdeingabe
        [node, "--test", str(JS_TESTS)],
        capture_output=True,
        text=True,
        timeout=60,
        check=False,
    )
    assert ergebnis.returncode == 0, ergebnis.stdout + ergebnis.stderr
