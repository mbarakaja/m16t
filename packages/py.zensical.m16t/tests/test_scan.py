"""Unit tests for parsed-structure definition discovery."""

from __future__ import annotations

import pytest

from zensical_m16t.scan import discover_definitions


def _codes(text: str) -> list[str]:
    return [definition.code for definition in discover_definitions(text, ("rc", "dc"))]


@pytest.mark.parametrize(
    "source",
    [
        "```markdown\n:rc:RC-01\n```",
        "~~~\n:rc:RC-01\n~~~",
        "  ```\n  :rc:RC-01\n  ```",
        "write `:rc:RC-01` inline",
        "show ``:rc:RC-01 and a ` tick`` here",
        "<!-- reserve :rc:RC-01 -->\nprose",
        "<!--\nreserve :rc:RC-01\nfor later\n-->\nprose",
        "prose\n\n    :rc:RC-01\n",
        "> ~~~\n> :rc:RC-01\n> ~~~",
        "> > ```markdown\n> > :rc:RC-01\n> > ```",
        "- item\n\n    ```\n    :rc:RC-01\n    ```",
        "!!! note\n    ```\n    :rc:RC-01\n    ```",
        "!!! note\n    A nested paragraph :rc:RC-01 is not supported.",
        "??? note\n    A details paragraph :rc:RC-01 is not supported.",
        "- item\n\n    A loose-list paragraph :rc:RC-01 is not supported.",
        "$:rc:RC-01$",
        "> A quoted :rc:RC-01 is not a definition.",
    ],
)
def test_protected_context_is_not_a_definition(source):
    assert _codes(source) == []


@pytest.mark.parametrize(
    "source",
    [
        "A def :rc:RC-01 here.",
        "| :rc:RC-01 | owns it |\n|--|--|\n| a | b |",
    ],
)
def test_live_context_is_a_definition(source):
    assert _codes(source) == ["RC-01"]


@pytest.mark.parametrize(
    "source",
    [
        "| :rc:RC-01 | text |\n|---|---|\n| a | b |",
        "## :rc:RC-01",
        "1. :rc:RC-01",
        "A paragraph containing :rc:RC-01.",
    ],
)
def test_each_supported_position_is_a_definition(source):
    assert _codes(source) == ["RC-01"]


def test_definition_list_term_is_not_a_supported_placement():
    assert _codes(":rc:RC-01\n: definition description") == []


def test_mixed_line_keeps_live_sigil_but_ignores_code_span():
    assert _codes("Real :rc:RC-01 and example `:rc:RC-02`.") == ["RC-01"]


def test_line_number_survives_protected_blocks():
    definitions = discover_definitions(
        "```\nexample :rc:RC-01\n```\n\nReal :rc:RC-02 here.\n", ("rc", "dc")
    )
    assert len(definitions) == 1
    assert definitions[0].code == "RC-02"
    assert definitions[0].line == 5


def test_explicit_decision_marker_in_heading_is_a_definition():
    definitions = discover_definitions(
        "### :dc:D2: Direct decision\n",
        ("rc", "dc"),
    )
    assert [(item.type, item.code, item.line) for item in definitions] == [
        ("dc", "D2", 1)
    ]


@pytest.mark.parametrize("level", range(2, 7))
def test_unmarked_decision_heading_is_not_a_definition(level):
    definitions = discover_definitions(
        f"{'#' * level} D2: Unmarked decision\n",
        ("rc", "dc"),
    )
    assert definitions == []


def test_blockquoted_explicit_decision_heading_is_not_a_definition():
    definitions = discover_definitions(
        "> ### :dc:D2: Quoted decision\n", ("rc", "dc")
    )
    assert definitions == []


def test_decision_marker_in_fenced_heading_is_not_discovered():
    definitions = discover_definitions(
        "> ```\n> ### :dc:D2: Example only\n> ```\n", ("rc", "dc")
    )
    assert definitions == []


@pytest.mark.parametrize(
    "code",
    [
        "CTIA-8.1-006",
        "CTIA-8.3-002a",
        "L1-01",
        "L6-999",
        "RC-21",
        "FR-TRACK-NAV-001",
        "BR-D-1.1",
        "FR-V-2.3",
        "HORI-PRS-2001",
    ],
)
def test_requirement_code_grammar_matches_spec_index(code):
    assert _codes(f":rc:{code}") == [code]


@pytest.mark.parametrize(
    "code",
    [
        "REQ-1",
        "CTIA-8.1-6",
        "CTIA-8.3-002A",
        "L7-01",
        "L1-1",
        "RC-1",
        "FR-TRACK-NAV-1",
        "FR-track-NAV-001",
        "HORI-PRS-201",
    ],
)
def test_invalid_requirement_code_is_not_a_definition(code):
    assert _codes(f":rc:{code}") == []


@pytest.mark.parametrize("code", ["D1", "D01", "D999"])
def test_decision_code_grammar_matches_spec_index(code):
    assert _codes(f":dc:{code}") == [code]


@pytest.mark.parametrize("code", ["DECISION-1", "D1.1", "d1"])
def test_invalid_decision_code_is_not_a_definition(code):
    assert _codes(f":dc:{code}") == []
