"""Unit tests for the tiny frontmatter reader."""

from __future__ import annotations

from zensical_m16t.frontmatter import (
    parse_definition_frontmatter,
    parse_document_frontmatter,
    parse_frontmatter,
    split_for_definition_scan,
    split_for_scan,
)


def test_reads_id_and_type():
    doc_id, doc_type, body_start = parse_frontmatter(
        "---\nid: ENG-ADR-001\ntype: adr\ntitle: X\n---\nbody\n"
    )
    assert (doc_id, doc_type) == ("ENG-ADR-001", "adr")
    assert body_start == 5


def test_tolerates_quoted_values():
    doc_id, doc_type, _ = parse_frontmatter(
        "---\nid: \"ENG-ADR-001\"\ntype: 'adr'\n---\n"
    )
    assert (doc_id, doc_type) == ("ENG-ADR-001", "adr")


def test_no_frontmatter_returns_none():
    assert parse_frontmatter("# Just a heading\n") == (None, None, 0)


def test_unterminated_frontmatter_is_ignored():
    assert parse_frontmatter("---\nid: X\nno closing fence\n") == (None, None, 0)


def test_split_for_scan_blanks_frontmatter_preserving_line_numbers():
    text = "---\nid: ENG-ADR-001\ntype: adr\n---\n:dc:D1 on line 5\n"
    doc_id, doc_type, scannable = split_for_scan(text)
    assert (doc_id, doc_type) == ("ENG-ADR-001", "adr")
    lines = scannable.split("\n")
    assert lines[0].strip() == "" and lines[3].strip() == ""  # frontmatter blanked
    assert lines[4] == ":dc:D1 on line 5"  # body intact, line number preserved


def test_definition_frontmatter_includes_status():
    text = "---\nid: X-PRD-001\ntype: prd\nstatus: superseded\n---\n:rc:RC-01\n"

    assert parse_definition_frontmatter(text) == (
        "X-PRD-001",
        "prd",
        "superseded",
        5,
    )
    doc_id, doc_type, status, scannable = split_for_definition_scan(text)
    assert (doc_id, doc_type, status) == ("X-PRD-001", "prd", "superseded")
    assert scannable.splitlines()[5] == ":rc:RC-01"


def test_document_frontmatter_includes_version():
    text = (
        "---\nid: ORD-PRD-001\ntype: prd\nstatus: draft\nversion: 1.2.3\n---\n# Title\n"
    )

    assert parse_document_frontmatter(text) == (
        "ORD-PRD-001",
        "prd",
        "draft",
        "1.2.3",
        6,
    )
