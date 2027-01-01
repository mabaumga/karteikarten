#!/usr/bin/env bash
# UI-Gate Stufe 1 für den Web-Adapter (KK-36): kein CDN, kein Inline-Skript, kein on…=, kein
# style=, kein confirm()/alert() in templates/, static/ und pwa/ (Konfiguration
# adapter/web/ui-waechter.toml). Der Wächter liegt im Chassis (Python, nur Standardbibliothek);
# gesucht wird CHASSIS_SRC, sonst ~/git/chassis/src.
set -euo pipefail
rust="$(cd "$(dirname "$0")/.." && pwd)"
wurzel="$(cd "$rust/.." && pwd)"
python="${PYTHON:-$wurzel/.venv/bin/python}"
chassis="${CHASSIS_SRC:-$HOME/git/chassis/src}"
if [ ! -f "$chassis/chassis/testing/ui_waechter.py" ]; then
    echo "ui-waechter: Chassis nicht gefunden ($chassis), CHASSIS_SRC setzen" >&2
    exit 1
fi
PYTHONPATH="$chassis" "$python" -m chassis.testing.ui_waechter --wurzel "$rust/adapter/web"
echo "ui-waechter: keine Funde"
