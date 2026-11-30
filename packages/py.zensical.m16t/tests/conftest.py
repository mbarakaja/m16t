"""Shared fixtures for guideline rendering tests."""

import shutil
from pathlib import Path

import pytest
from zensical_m16t.runtime import _STATES

FIXTURES = Path(__file__).resolve().parents[3] / "fixtures" / "guidelines"


@pytest.fixture
def guideline_sources(tmp_path):
    _STATES.clear()
    for path in FIXTURES.glob("*.md"):
        shutil.copyfile(path, tmp_path / path.name)
    yield tmp_path
    _STATES.clear()
