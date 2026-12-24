"""Befunde aus den HTTP-Szenarien (KK-15): KK-20 bis KK-24.

Unbrauchbare Eingaben fuehren zu einer Meldung statt zu HTTP 500, und die Pflicht zum
Kennwortwechsel greift tatsaechlich.
"""

import json

import pytest
from django.contrib.auth.models import User
from django.urls import reverse

from karteikarten.models import (
    BenutzerStatistik,
    Jahrgangsstufe,
    Karteikarte,
    Lernblock,
    Test,
)


@pytest.fixture
def lena(db):
    return User.objects.create_user("lena", password="geheim123")


@pytest.fixture
def chef(db):
    return User.objects.create_user("chef", password="geheim123", is_staff=True)


@pytest.fixture
def block(db):
    return Lernblock.objects.create(name="Unit 1")


@pytest.fixture
def karte(block):
    return Karteikarte.objects.create(
        lernblock=block, begriff="Haus", definition="house"
    )


# --- KK-20: Pflicht zum Kennwortwechsel ----------------------------------------------------


def _mit_pflicht(user):
    stats = BenutzerStatistik.get_or_create_for_user(user)
    stats.muss_passwort_aendern = True
    stats.save()


@pytest.mark.parametrize(
    "name", ["dashboard", "mehr", "profil", "test_liste", "sync_pull", "health"]
)
def test_mit_pflicht_geht_jede_seite_zum_kennwortwechsel(client, lena, name):
    _mit_pflicht(lena)
    client.force_login(lena)

    antwort = client.get(reverse(name))

    assert antwort.status_code == 302
    assert antwort.url == reverse("passwort_aendern")


@pytest.mark.parametrize(
    "name", ["passwort_aendern", "login", "manifest", "service_worker"]
)
def test_mit_pflicht_bleiben_diese_seiten_offen(client, lena, name):
    _mit_pflicht(lena)
    client.force_login(lena)

    assert client.get(reverse(name)).status_code == 200


def test_mit_pflicht_ist_die_abmeldung_erlaubt(client, lena):
    _mit_pflicht(lena)
    client.force_login(lena)

    assert client.post(reverse("logout")).url == reverse("login")


def test_mit_pflicht_bleibt_eine_unbekannte_adresse_404(client, lena):
    _mit_pflicht(lena)
    client.force_login(lena)

    assert client.get("/gibt-es-nicht/").status_code == 404


def test_ohne_pflicht_bleibt_alles_offen(client, lena):
    client.force_login(lena)

    assert client.get(reverse("dashboard")).status_code == 200


# --- KK-21: Profil -----------------------------------------------------------------------------


@pytest.mark.parametrize("stufe", ["abc", "999999"])
def test_profil_weist_ungueltige_jahrgangsstufe_ab(client, lena, stufe):
    client.force_login(lena)

    antwort = client.post(
        reverse("profil"), {"first_name": "Lena", "jahrgangsstufe": stufe}
    )

    assert antwort.status_code == 200
    assert "gibt es nicht" in antwort.content.decode()
    lena.refresh_from_db()
    assert lena.first_name == ""
    assert (
        BenutzerStatistik.get_or_create_for_user(lena).bevorzugte_jahrgangsstufe is None
    )


def test_profil_speichert_vorhandene_jahrgangsstufe(client, lena):
    stufe = Jahrgangsstufe.objects.create(stufe=7)
    client.force_login(lena)

    antwort = client.post(
        reverse("profil"), {"first_name": "Lena", "jahrgangsstufe": str(stufe.pk)}
    )

    assert antwort.status_code == 302
    assert (
        BenutzerStatistik.get_or_create_for_user(lena).bevorzugte_jahrgangsstufe
        == stufe
    )


# --- KK-22: doppelter Begriff ----------------------------------------------------------------


def test_karte_anlegen_mit_vorhandenem_begriff_zeigt_meldung(
    client, chef, block, karte
):
    client.force_login(chef)

    antwort = client.post(
        reverse("karte_create", args=[block.pk]),
        {"begriff": "Haus", "definition": "home"},
    )

    assert antwort.status_code == 200
    assert "gibt es in diesem Block schon" in antwort.content.decode()
    assert Karteikarte.objects.count() == 1


def test_karte_umbenennen_auf_vorhandenen_begriff_zeigt_meldung(
    client, chef, block, karte
):
    zweite = Karteikarte.objects.create(
        lernblock=block, begriff="Baum", definition="tree"
    )
    client.force_login(chef)

    antwort = client.post(reverse("karte_edit", args=[zweite.pk]), {"begriff": "Haus"})

    assert antwort.status_code == 200
    zweite.refresh_from_db()
    assert zweite.begriff == "Baum"


def test_karte_bearbeiten_mit_eigenem_begriff_bleibt_moeglich(
    client, chef, block, karte
):
    client.force_login(chef)

    antwort = client.post(
        reverse("karte_edit", args=[karte.pk]),
        {"begriff": "Haus", "definition": "building"},
    )

    assert antwort.status_code == 302
    karte.refresh_from_db()
    assert karte.definition == "building"


# --- KK-23: Ziel beim Uebernehmen in einen Test ----------------------------------------------


@pytest.mark.parametrize("ziel", [{}, {"test": "abc"}])
def test_uebernehmen_mit_unbrauchbarem_ziel_ist_404(client, lena, karte, ziel):
    client.force_login(lena)

    antwort = client.post(
        reverse("test_karten_uebernehmen", args=[karte.lernblock.pk]),
        {"karten": [karte.pk], **ziel},
    )

    assert antwort.status_code == 404
    assert Test.objects.count() == 0


def test_uebernehmen_in_eigenen_test_bleibt_moeglich(client, lena, karte):
    test = Test.objects.create(benutzer=lena, name="Klausur")
    client.force_login(lena)

    antwort = client.post(
        reverse("test_karten_uebernehmen", args=[karte.lernblock.pk]),
        {"karten": [karte.pk], "test": str(test.pk)},
    )

    assert antwort.status_code == 302
    assert test.karten.count() == 1


# --- KK-24: Sync-Push ----------------------------------------------------------------------


def _push(client, nutzlast):
    return client.post(
        reverse("sync_push"), json.dumps(nutzlast), content_type="application/json"
    )


@pytest.mark.parametrize("nutzlast", [[1, 2], "text", 5])
def test_push_ohne_objekt_ist_400(client, lena, nutzlast):
    client.force_login(lena)

    antwort = _push(client, nutzlast)

    assert antwort.status_code == 400
    assert antwort.json() == {"error": "Invalid JSON"}


def test_push_mit_karte_ohne_zahl_ist_400(client, lena, karte):
    client.force_login(lena)

    antwort = _push(client, {"type": "antwort", "karte_id": "abc", "richtig": True})

    assert antwort.status_code == 400
    assert antwort.json() == {"error": "Invalid karte_id"}


def test_push_mit_unbekannter_karte_bleibt_404(client, lena, karte):
    client.force_login(lena)

    assert _push(client, {"type": "antwort", "karte_id": 999999}).status_code == 404


def test_push_falsche_antwort_setzt_die_serie_nicht(client, lena, karte):
    client.force_login(lena)

    antwort = _push(client, {"type": "antwort", "karte_id": karte.pk, "richtig": False})

    assert antwort.status_code == 200
    stats = BenutzerStatistik.get_or_create_for_user(lena)
    assert (stats.gesamt_gelernt, stats.gesamt_richtig, stats.streak) == (1, 0, 0)


def test_push_richtige_antwort_setzt_die_serie(client, lena, karte):
    client.force_login(lena)

    _push(client, {"type": "antwort", "karte_id": karte.pk, "richtig": True})

    stats = BenutzerStatistik.get_or_create_for_user(lena)
    assert (stats.gesamt_gelernt, stats.gesamt_richtig, stats.streak) == (1, 1, 1)
