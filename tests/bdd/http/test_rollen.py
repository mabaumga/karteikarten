"""Szenarien aus ``features/http/rollen.feature``."""

from pytest_bdd import scenarios

from . import conftest as _  # noqa: F401

scenarios("../../../features/http/rollen.feature")
