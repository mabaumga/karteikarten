"""Die Szenarien kennen kein Django: Schritte und Saat sprechen nur HTTP und SQL.

Die Instanz startet die Anwendung als Kindprozess (``instanz.py``); importiert wird sie nie.
"""

import ast
from pathlib import Path

VERZEICHNIS = Path(__file__).parent


def test_kein_modul_der_szenarien_importiert_django_oder_den_dienst() -> None:
    verboten = ("django", "config", "karteikarten")
    funde: list[str] = []
    for datei in sorted(VERZEICHNIS.glob("*.py")):
        baum = ast.parse(datei.read_text(encoding="utf-8"))
        for knoten in ast.walk(baum):
            namen: list[str] = []
            if isinstance(knoten, ast.Import):
                namen = [a.name for a in knoten.names]
            elif (
                isinstance(knoten, ast.ImportFrom)
                and knoten.level == 0
                and knoten.module
            ):
                namen = [knoten.module]
            funde += [
                f"{datei.name}: {n}" for n in namen if n.split(".")[0] in verboten
            ]
    assert not funde, funde
