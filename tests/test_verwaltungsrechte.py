"""Verwaltungs-Views verlangen serverseitig is_staff (KK-11).

Die Oberflaeche blendet die Links nur aus; wer die Adresse kennt, ruft sie direkt auf.
"""

import pytest
from django.contrib.auth.models import User
from django.urls import reverse

from karteikarten.models import Karteikarte, Lernblock

VERWALTUNG = [
    ("lernblock_create", None),
    ("lernblock_edit", "block"),
    ("lernblock_delete", "block"),
    ("karten_liste", "block"),
    ("karte_create", "block"),
    ("karte_edit", "karte"),
    ("karte_delete", "karte"),
    ("csv_import", "block"),
    ("buecher", None),
    ("buch_create", None),
    ("benutzer_liste", None),
    ("benutzer_erstellen", None),
    ("backup_liste", None),
    ("backup_erstellen", None),
]


@pytest.fixture
def karte(db):
    block = Lernblock.objects.create(name="Unit 1")
    return Karteikarte.objects.create(lernblock=block, begriff="a", definition="b")


@pytest.mark.parametrize("name, objekt", VERWALTUNG)
def test_ohne_staff_recht_kein_zugriff(client, karte, name, objekt):
    client.force_login(User.objects.create_user("lernende", password="geheim123"))
    args = {"block": [karte.lernblock.pk], "karte": [karte.pk], None: []}[objekt]
    url = reverse(name, args=args)
    daten = {"name": "neu", "begriff": "x", "definition": "y"}

    for antwort in (client.get(url), client.post(url, daten)):
        assert antwort.status_code == 302
        assert antwort.url == reverse("dashboard")
    assert list(Lernblock.objects.values_list("name", flat=True)) == ["Unit 1"]
    assert list(Karteikarte.objects.values_list("begriff", flat=True)) == ["a"]
