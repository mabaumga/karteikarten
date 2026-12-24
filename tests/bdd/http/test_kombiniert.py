"""Szenarien aus ``features/http/kombiniert.feature``."""

from pytest_bdd import scenarios

from . import conftest as _  # noqa: F401

scenarios("../../../features/http/kombiniert.feature")
