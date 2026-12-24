"""Szenarien aus ``features/http/sync.feature``."""

from pytest_bdd import scenarios

from . import conftest as _  # noqa: F401

scenarios("../../../features/http/sync.feature")
