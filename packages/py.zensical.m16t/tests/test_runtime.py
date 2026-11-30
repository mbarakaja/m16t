"""Strict-mode duplicate behavior of the shared index cache (``IndexState``)."""

from __future__ import annotations

import os

import pytest
from zensical_m16t.runtime import IndexState

_TYPES = ("rc", "dc")
_ADR = "---\nid: {id}\ntype: adr\n---\n"


def _default_id(rel):
    sequence = 100 + sum(ord(char) for char in str(rel)) % 900
    return f"TEST-PRD-{sequence:03d}"


def _write(base, rel, text):
    path = base / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    if not text.startswith("---\n"):
        text = f"---\nid: {_default_id(rel)}\ntype: prd\n---\n" + text
    path.write_text(text, encoding="utf-8")


def _set_mtime_ns(path, ns):
    os.utime(path, ns=(ns, ns))


def test_strict_resolve_allows_same_decision_code_in_two_documents(tmp_path):
    _write(tmp_path, "adr/1.md", _ADR.format(id="ENG-ADR-001") + ":dc:D1 here.\n")
    _write(tmp_path, "adr/2.md", _ADR.format(id="ENG-ADR-002") + ":dc:D1 here.\n")

    index = IndexState(str(tmp_path), _TYPES, strict=True).resolve()

    assert ("dc", "ENG-ADR-001/D1") in index
    assert ("dc", "ENG-ADR-002/D1") in index


def test_strict_resolve_raises_on_within_document_decision_duplicate(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001") + ":dc:D1 first\n\n:dc:D1 again\n",
    )

    with pytest.raises(ValueError, match="ENG-ADR-001/D1"):
        IndexState(str(tmp_path), _TYPES, strict=True).resolve()


def test_strict_resolve_raises_on_within_document_requirement_duplicate(tmp_path):
    _write(tmp_path, "a.md", ":rc:RC-01\n\n:rc:RC-01\n")

    with pytest.raises(ValueError, match="RC-01"):
        IndexState(str(tmp_path), _TYPES, strict=True).resolve()


def test_strict_resolve_stays_fatal_on_a_second_call(tmp_path):
    # A cached index must never mask a strict duplicate: a second resolve()
    # with the corpus unchanged has to raise again, not return the cache.
    duplicate = "---\nid: DUP-PRD-001\ntype: prd\n---\n:rc:RC-01\n"
    _write(tmp_path, "a.md", duplicate)
    _write(tmp_path, "b.md", duplicate)
    state = IndexState(str(tmp_path), _TYPES, strict=True)

    with pytest.raises(ValueError, match="RC-01"):
        state.resolve()
    with pytest.raises(ValueError, match="RC-01"):
        state.resolve()


def test_strict_resolve_recovers_when_the_duplicate_is_removed(tmp_path):
    # Removing one definition changes the file set, so the cache must re-scan
    # and clear the fatal state rather than keep raising.
    duplicate = "---\nid: DUP-PRD-001\ntype: prd\n---\n:rc:RC-01\n"
    _write(tmp_path, "a.md", duplicate)
    _write(tmp_path, "b.md", duplicate)
    state = IndexState(str(tmp_path), _TYPES, strict=True)
    with pytest.raises(ValueError):
        state.resolve()

    (tmp_path / "b.md").unlink()

    index = state.resolve()
    assert ("rc", "DUP-PRD-001/RC-01") in index


def test_config_mtime_tracks_the_optional_workspace_configuration(tmp_path):
    """
    Given an index has a separate configuration root
    When the optional m16t.toml file is created
    Then its modification time is included in the cache signature
    """
    # Arrange
    docs = tmp_path / "docs"
    config_root = tmp_path / "workspace"
    docs.mkdir()
    config_root.mkdir()
    state = IndexState(str(docs), _TYPES, strict=False, config_root=str(config_root))

    # Act
    before = state._config_mtime()
    config = config_root / "m16t.toml"
    config.write_text('[workspace]\nincludes = ["docs"]\n', encoding="utf-8")
    after = state._config_mtime()

    # Assert
    assert before == 0
    assert after > before


def test_deleting_a_non_newest_definition_file_invalidates_the_cache(tmp_path):
    # The old newest-mtime-only key missed this: delete a file that is NOT the
    # newest and its definition must still drop out of the cached index.
    _write(tmp_path, "old.md", ":rc:RC-01\n")
    _write(tmp_path, "new.md", ":rc:RC-02\n")
    _set_mtime_ns(tmp_path / "old.md", 1_000_000_000_000_000_000)
    _set_mtime_ns(tmp_path / "new.md", 2_000_000_000_000_000_000)  # strictly newest
    state = IndexState(str(tmp_path), _TYPES, strict=False)
    assert ("rc", "TEST-PRD-674/RC-01") in state.resolve()

    (tmp_path / "old.md").unlink()

    index = state.resolve()
    assert ("rc", "TEST-PRD-674/RC-01") not in index
    assert ("rc", "TEST-PRD-685/RC-02") in index
