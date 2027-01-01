"""Saat-Schicht der HTTP-Szenarien für die Rust-Fassung (``KK_SAAT=saat_rust:RustTestdaten``).

Gleiche Tabellen wie Django (Rust liest das Django-Schema), nur die Sitzungen liegen in
``rs_sitzung``: gespeichert wird der SHA-256 des Tokens, das Cookie ``sessionid`` trägt das Token
selbst (ADR 0002, Entscheidung E5 in ``rust/docs/entscheidungen.md``).
"""

from __future__ import annotations

import hashlib
import json
import secrets
from datetime import UTC, datetime, timedelta
from typing import Any

from tests.bdd.http.testdaten import SqlTestdaten


class RustTestdaten(SqlTestdaten):
    __test__ = False

    def aufraeumen(self) -> None:
        self.abfragen("DELETE FROM rs_sitzung")
        super().aufraeumen()

    def sitzung(
        self, daten: dict[str, Any], *, gueltig: timedelta = timedelta(hours=1)
    ) -> str:
        token = secrets.token_hex(32)
        konto = int(daten["_auth_user_id"])
        rest = {k: v for k, v in daten.items() if not k.startswith("_auth_")}
        self.abfragen(
            "INSERT INTO rs_sitzung (token_hash, benutzer_id, ablauf, daten) VALUES (?, ?, ?, ?)",
            (
                hashlib.sha256(token.encode()).hexdigest(),
                konto,
                self._zeit(datetime.now(UTC) + gueltig),
                json.dumps(rest),
            ),
        )
        return token

    def benutzer_sitzung(self, benutzer_id: int) -> str:
        return self.sitzung({"_auth_user_id": str(benutzer_id)})
