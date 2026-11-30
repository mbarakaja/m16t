from __future__ import annotations

from types import SimpleNamespace

import pytest
from zensical_m16t.extension import _resolve_docs_dir


def test_resolve_docs_dir_uses_the_live_zensical_configuration(tmp_path, monkeypatch):
    """
    Given the host exposes a configured Zensical root and docs directory
    When the extension resolves its docs directory
    Then the configured path is returned
    """
    # Arrange
    config = {"root_dir": str(tmp_path), "docs_dir": "manual"}
    monkeypatch.setattr(
        "zensical_m16t.extension.importlib.import_module",
        lambda _name: SimpleNamespace(get_config=lambda: config),
    )

    # Act
    docs_dir = _resolve_docs_dir()

    # Assert
    assert docs_dir == str(tmp_path / "manual")


def test_resolve_docs_dir_requires_a_zensical_configuration(monkeypatch):
    """
    Given the host does not provide a usable Zensical configuration
    When the extension resolves its docs directory
    Then it explains that docs_dir must be supplied explicitly
    """
    # Arrange
    monkeypatch.setattr(
        "zensical_m16t.extension.importlib.import_module",
        lambda _name: (_ for _ in ()).throw(ImportError("missing zensical")),
    )

    # Act
    operation = _resolve_docs_dir

    # Assert
    with pytest.raises(RuntimeError, match="pass 'docs_dir' explicitly"):
        operation()
