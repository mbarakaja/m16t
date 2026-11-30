from __future__ import annotations

from zensical_m16t.index import build_index, mtime_signature


def _default_id(rel):
    sequence = 100 + sum(ord(char) for char in str(rel)) % 900
    return f"TEST-PRD-{sequence:03d}"


def _qualified(rel, code):
    return f"{_default_id(rel)}/{code}"


def _write(base, rel, text):
    path = base / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    if not text.startswith("---\n"):
        text = f"---\nid: {_default_id(rel)}\ntype: prd\n---\n" + text
    path.write_text(text, encoding="utf-8")
    return path


def test_build_index_discovers_definitions(tmp_path):
    # Both requirement and decision identities are document-qualified by Core.
    _write(
        tmp_path,
        "product/x/adr/1.md",
        "---\nid: X-ADR-001\ntype: adr\n---\n"
        "| :rc:CTIA-8.1-001 | must be standalone |\n\nSee :dc:D1 too.\n",
    )
    # A bare mention is NOT a definition — only the sigil defines.
    _write(tmp_path, "product/x/trd/t.md", "refers CTIA-8.1-001 only\n")

    index, duplicates = build_index(str(tmp_path))

    assert duplicates == []
    assert set(index) == {
        ("rc", "X-ADR-001/CTIA-8.1-001"),
        ("dc", "X-ADR-001/D1"),
    }
    rc = index[("rc", "X-ADR-001/CTIA-8.1-001")]
    assert rc.src == "product/x/adr/1.md"
    assert rc.anchor == "rc--X-ADR-001--CTIA-8.1-001"
    dc = index[("dc", "X-ADR-001/D1")]
    assert dc.anchor == "dc--X-ADR-001--D1"


def test_duplicate_definitions_are_reported(tmp_path):
    _write(tmp_path, "a.md", ":rc:RC-99\n\n:rc:RC-99\n")

    index, duplicates = build_index(str(tmp_path))

    assert ("rc", _qualified("a.md", "RC-99")) in index
    assert len(duplicates) == 1
    assert duplicates[0].paths == ("a.md", "a.md")


def test_example_in_code_or_comment_is_not_a_definition(tmp_path):
    # Every context the renderer never anchors must be ignored by the scanner too
    # (PR #263 blocking issue #1). See test_scan_parity for the render-parity proof.
    _write(tmp_path, "fenced.md", "```markdown\n:rc:RC-01\n```\n")
    _write(tmp_path, "tilde.md", "~~~\n:rc:RC-02\n~~~\n")
    _write(tmp_path, "inline.md", "Write `:rc:RC-03` in the cell.\n")
    _write(tmp_path, "comment.md", "<!-- reserve :rc:RC-04 for later -->\n")
    _write(tmp_path, "multiline.md", "<!--\nreserve :rc:RC-05\nlater\n-->\n")
    _write(tmp_path, "indented.md", "prose\n\n    :rc:RC-06\n")

    index, duplicates = build_index(str(tmp_path))

    assert index == {}
    assert duplicates == []


def test_real_definition_sharing_a_line_with_a_code_span_is_indexed(tmp_path):
    _write(tmp_path, "a.md", "Real def :rc:RC-01 and unrelated `code` here.\n")

    index, duplicates = build_index(str(tmp_path))

    assert set(index) == {("rc", _qualified("a.md", "RC-01"))}
    assert duplicates == []


def test_real_def_plus_example_of_same_code_is_not_a_false_duplicate(tmp_path):
    # A definition on one page and an *example* of the same code on another must
    # not collide — the example was the source of the strict-mode false duplicate.
    _write(tmp_path, "def.md", "The requirement :rc:RC-01 is defined here.\n")
    _write(tmp_path, "example.md", "For instance, write `:rc:RC-01` in the cell.\n")

    index, duplicates = build_index(str(tmp_path))

    assert ("rc", _qualified("def.md", "RC-01")) in index
    assert index[("rc", _qualified("def.md", "RC-01"))].src == "def.md"
    assert duplicates == []


def test_real_def_plus_quoted_fence_example_is_not_a_false_duplicate(tmp_path):
    _write(tmp_path, "def.md", "The requirement :rc:RC-01 is defined here.\n")
    _write(tmp_path, "example.md", "> ~~~\n> :rc:RC-01\n> ~~~\n")

    index, duplicates = build_index(str(tmp_path))

    assert index[("rc", _qualified("def.md", "RC-01"))].src == "def.md"
    assert duplicates == []


def test_line_number_is_correct_past_a_neutralized_block(tmp_path):
    # Neutralizing must preserve line offsets so the reported line still points at
    # the definition.
    _write(
        tmp_path, "a.md", "```\nexample :rc:RC-01\n```\n\nReal def :rc:RC-02 here.\n"
    )

    index, _ = build_index(str(tmp_path))

    assert ("rc", _qualified("a.md", "RC-01")) not in index
    assert index[("rc", _qualified("a.md", "RC-02"))].line == 9


def test_invalid_requirement_and_decision_codes_are_not_indexed(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001")
        + ":rc:REQ-1\n:rc:RC-1\n:dc:DECISION-1\n:dc:D1.1\n",
    )

    index, duplicates = build_index(str(tmp_path))

    assert index == {}
    assert duplicates == []


def test_terminal_document_definitions_are_not_indexed(tmp_path):
    _write(
        tmp_path,
        "old.md",
        "---\nid: X-PRD-009\ntype: prd\nstatus: superseded\n---\n:rc:RC-01\n",
    )
    _write(tmp_path, "live.md", ":rc:RC-01\n")

    index, duplicates = build_index(str(tmp_path))

    assert index[("rc", _qualified("live.md", "RC-01"))].src == "live.md"
    assert duplicates == []


_ADR = "---\nid: {id}\ntype: adr\n---\n"


def test_same_decision_code_in_two_documents_is_not_a_duplicate(tmp_path):
    # Decision codes are document-qualified, so the same D1 in two ADRs is fine.
    _write(tmp_path, "adr/1.md", _ADR.format(id="ENG-ADR-001") + ":dc:D1 here.\n")
    _write(tmp_path, "adr/2.md", _ADR.format(id="ENG-ADR-002") + ":dc:D1 here.\n")

    index, duplicates = build_index(str(tmp_path))

    assert duplicates == []
    assert ("dc", "ENG-ADR-001/D1") in index
    assert ("dc", "ENG-ADR-002/D1") in index


def test_duplicate_decision_code_within_one_document_is_reported(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001") + ":dc:D1 first\n\n:dc:D1 again\n",
    )

    index, duplicates = build_index(str(tmp_path))

    assert ("dc", "ENG-ADR-001/D1") in index
    assert len(duplicates) == 1
    assert duplicates[0].paths == ("adr/1.md", "adr/1.md")


def test_explicit_decision_marker_in_heading_is_indexed(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001") + "### :dc:D1: Multi-language support\n",
    )

    index, _ = build_index(str(tmp_path))

    assert ("dc", "ENG-ADR-001/D1") in index
    assert index[("dc", "ENG-ADR-001/D1")].anchor == "dc--ENG-ADR-001--D1"


def test_unmarked_decision_heading_is_not_indexed_in_an_adr(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001") + "### D1: Multi-language support\n",
    )

    index, duplicates = build_index(str(tmp_path))

    assert not [key for key in index if key[0] == "dc"]
    assert duplicates == []


def test_blockquoted_explicit_decision_heading_is_not_indexed(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001") + "> ### :dc:D1: Quoted heading\n",
    )

    index, duplicates = build_index(str(tmp_path))

    assert ("dc", "ENG-ADR-001/D1") not in index
    assert duplicates == []


def test_unmarked_decision_heading_does_not_collide_with_sigil(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001") + ":dc:D1 defined\n\n### D1: also here\n",
    )

    _index, duplicates = build_index(str(tmp_path))

    assert duplicates == []


def test_decision_without_document_id_is_skipped(tmp_path):
    # A decision needs a document id to be qualified/referenced; without one it is
    # not indexed (rather than colliding globally as a bare D1).
    _write(
        tmp_path,
        "loose.md",
        "---\ntype: adr\n---\n:dc:D1 with no frontmatter id\n",
    )

    index, duplicates = build_index(str(tmp_path))

    assert index == {}
    assert duplicates == []


def test_explicit_decision_outside_adr_or_amendment_is_skipped(tmp_path):
    _write(
        tmp_path,
        "prd/1.md",
        "---\nid: EXAMPLE-PRD-001\ntype: prd\n---\nParagraph :dc:D1.\n",
    )

    index, duplicates = build_index(str(tmp_path))

    assert ("dc", "EXAMPLE-PRD-001/D1") in index
    assert duplicates == []


def test_mtime_signature_changes_on_edit_add_and_delete(tmp_path):
    import os

    path = _write(tmp_path, "a.md", ":rc:RC-01\n")
    first = mtime_signature(str(tmp_path))

    # An edit (bumped mtime) changes the signature.
    os.utime(path, ns=(2_000_000_000_000_000_000, 2_000_000_000_000_000_000))
    after_edit = mtime_signature(str(tmp_path))
    assert after_edit != first

    # Adding a file changes the signature.
    _write(tmp_path, "b.md", ":rc:RC-02\n")
    after_add = mtime_signature(str(tmp_path))
    assert after_add != after_edit

    # Deleting a file changes the signature (a set key, not just the newest mtime).
    (tmp_path / "b.md").unlink()
    after_delete = mtime_signature(str(tmp_path))
    assert after_delete != after_add
    assert after_delete == after_edit
