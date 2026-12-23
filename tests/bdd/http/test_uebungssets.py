"""Szenarien aus ``features/http/uebungssets.feature``."""

from pytest_bdd import scenarios

from . import conftest as _  # noqa: F401

scenarios("../../../features/http/uebungssets.feature")
