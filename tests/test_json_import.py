"""Fachregeln des JSON-Imports (KK-18, Massstab fuer den Upload der Rust-Fassung).

Die Django-Fassung importiert per Scheduler aus `data/import`; die Rust-Fassung nimmt
dieselben Dateien per Upload an (entschieden 24.12.2026). Was dabei mit Lehrwerk,
Einheit, Block, Karten und dem Lernstand geschieht, legen diese Tests fest. Django gilt.
"""

import json
from pathlib import Path

import pytest
from django.contrib.auth.models import User

from karteikarten.models import (
    BenutzerKarteStatus,
    ImportLog,
    Karteikarte,
    Lehrwerk,
    LehrwerkUnit,
    Lernblock,
)
from karteikarten.services.json_importer import JSONImporter


def inhalt(karten=None, block="Vokabeln 1", **meta):
    return {
        "meta": {
            "fach": "Englisch",
            "lehrwerk": "Green Line",
            "band": 1,
            "klasse": 5,
            **meta,
        },
        "felder": {"vorne": "Englisch", "hinten": "Deutsch"},
        "inhalt": [
            {
                "name": "Unit 1",
                "bloecke": [
                    {
                        "name": block,
                        "karten": karten
                        if karten is not None
                        else [
                            {"vorne": "house", "hinten": "Haus"},
                            {
                                "vorne": "tree",
                                "hinten": "Baum",
                                "beispiel": "a big tree",
                            },
                        ],
                    }
                ],
            }
        ],
    }


@pytest.fixture
def importer(db, tmp_path):
    (tmp_path / "import").mkdir()
    (tmp_path / "archive").mkdir()
    return JSONImporter(
        import_dir=str(tmp_path / "import"), archive_dir=str(tmp_path / "archive")
    )


def lege_ab(importer: JSONImporter, name: str, daten) -> Path:
    pfad = Path(importer.import_dir) / name
    text = daten if isinstance(daten, str) else json.dumps(daten, ensure_ascii=False)
    pfad.write_text(text, encoding="utf-8")
    return pfad


def test_gueltige_datei_legt_lehrwerk_einheit_block_und_karten_an(importer):
    log = importer.import_file(lege_ab(importer, "gl1.json", inhalt()))

    assert log.status == "success"
    assert (log.anzahl_bloecke, log.anzahl_karten) == (1, 2)
    lehrwerk = Lehrwerk.objects.get(name="Green Line", band="1")
    assert lehrwerk.schulfach is not None and lehrwerk.schulfach.name == "Englisch"
    assert lehrwerk.jahrgangsstufe is not None and lehrwerk.jahrgangsstufe.stufe == 5
    block = Lernblock.objects.get(lehrwerk_unit__lehrwerk=lehrwerk, name="Vokabeln 1")
    assert block.bidirektional is True
    assert block.feld_konfiguration == {"vorne": "Englisch", "hinten": "Deutsch"}
    assert sorted(block.karten.values_list("begriff", flat=True)) == ["house", "tree"]
    assert block.karten.get(begriff="tree").beispiele == "a big tree"


def test_datei_wandert_nach_dem_import_ins_archiv(importer):
    pfad = lege_ab(importer, "gl1.json", inhalt())
    log = importer.import_file(pfad)

    assert not pfad.exists()
    assert Path(log.archiv_pfad).name.startswith("success_")


def test_dieselbe_datei_ein_zweites_mal_wird_uebersprungen(importer):
    importer.import_file(lege_ab(importer, "gl1.json", inhalt()))
    log = importer.import_file(lege_ab(importer, "gl1-kopie.json", inhalt()))

    assert log.status == "skipped"
    assert Lernblock.objects.count() == 1


@pytest.mark.parametrize(
    ("daten", "meldung"),
    [
        ({"inhalt": []}, "Fehlendes 'meta' Feld"),
        ({"meta": {"fach": "E", "lehrwerk": "L"}}, "Fehlendes 'inhalt' Feld"),
        ({"meta": {"lehrwerk": "L"}, "inhalt": [{}]}, "Fehlendes 'meta.fach' Feld"),
        (
            {"meta": {"fach": "E", "lehrwerk": "L"}, "inhalt": []},
            "'inhalt' darf nicht leer sein",
        ),
        (inhalt(karten=[]), "Mindestens 1 Karte(n) erforderlich"),
        (inhalt(karten=[{"vorne": "x"}]), "Fehlendes 'hinten' Feld"),
    ],
)
def test_ungueltige_datei_legt_nichts_an_und_wird_als_fehler_archiviert(
    importer, daten, meldung
):
    log = importer.import_file(lege_ab(importer, "kaputt.json", daten))

    assert log.status == "error"
    assert meldung in log.nachricht
    assert Path(log.archiv_pfad).name.startswith("error_")
    assert Lehrwerk.objects.count() == 0
    assert Karteikarte.objects.count() == 0


def test_kein_json_ist_ein_fehler(importer):
    log = importer.import_file(lege_ab(importer, "kaputt.json", "{kein json"))

    assert log.status == "error"
    assert ImportLog.objects.filter(status="success").count() == 0


def test_geaenderte_datei_ersetzt_die_karten_des_blocks(importer):
    importer.import_file(lege_ab(importer, "v1.json", inhalt()))
    importer.import_file(
        lege_ab(
            importer,
            "v2.json",
            inhalt(karten=[{"vorne": "house", "hinten": "das Haus"}]),
        )
    )

    assert Lernblock.objects.count() == 1
    assert LehrwerkUnit.objects.count() == 1
    assert list(Karteikarte.objects.values_list("begriff", "definition")) == [
        ("house", "das Haus")
    ]


def test_erneuter_import_eines_blocks_loescht_den_lernstand_seiner_karten(importer):
    """Fachregel mit Folgen: Karten werden geloescht und neu angelegt, der persoenliche
    Leitner-Stand (BenutzerKarteStatus) faellt per CASCADE mit weg -- auch fuer Karten,
    deren Inhalt gleich bleibt."""
    importer.import_file(lege_ab(importer, "v1.json", inhalt()))
    lena = User.objects.create_user(username="lena", password="x")
    haus = Karteikarte.objects.get(begriff="house")
    BenutzerKarteStatus.objects.create(benutzer=lena, karte=haus, fach=4)

    importer.import_file(
        lege_ab(
            importer,
            "v2.json",
            inhalt(
                karten=[
                    {"vorne": "house", "hinten": "Haus"},
                    {"vorne": "tree", "hinten": "Baum", "beispiel": "a tall tree"},
                ]
            ),
        )
    )

    assert Karteikarte.objects.filter(begriff="house").exists()
    assert not Karteikarte.objects.filter(pk=haus.pk).exists()
    assert BenutzerKarteStatus.objects.filter(benutzer=lena).count() == 0


def test_doppelter_begriff_in_einer_datei_ergibt_eine_karte_mit_dem_letzten_inhalt(
    importer,
):
    log = importer.import_file(
        lege_ab(
            importer,
            "doppelt.json",
            inhalt(
                karten=[
                    {"vorne": "house", "hinten": "Haus"},
                    {"vorne": "house", "hinten": "Gebaeude"},
                ]
            ),
        )
    )

    assert log.anzahl_karten == 2
    assert list(Karteikarte.objects.values_list("begriff", "definition")) == [
        ("house", "Gebaeude")
    ]


def test_beispiel_als_objekt_und_zusatz_werden_als_text_und_json_abgelegt(importer):
    importer.import_file(
        lege_ab(
            importer,
            "zusatz.json",
            inhalt(
                karten=[
                    {
                        "vorne": "go",
                        "hinten": "gehen",
                        "beispiel": {"en": "I go", "de": "ich gehe"},
                        "zusatz": {"Simple Past": "went", "Partizip": "gone"},
                        "tags": "verb",
                        "seite": 12,
                    }
                ]
            ),
        )
    )

    karte = Karteikarte.objects.get(begriff="go")
    assert karte.beispiele == "en: I go / de: ich gehe"
    assert karte.beispiel_json == {"en": "I go", "de": "ich gehe"}
    assert (karte.zusatz_label, karte.zusatz_wert) == ("Simple Past", "went")
    assert karte.zusatz_json == {"Simple Past": "went", "Partizip": "gone"}
    assert karte.tags == ["verb"]
    assert karte.seite == "12"
