from __future__ import annotations

import markdown
import pytest
from zensical_m16t.runtime import _STATES

_PRD = "---\nid: {id}\ntype: prd\n---\n"


def _md(tmp_path, page_src, *, extra=None, strict=False):
    # Isolate the module-global index cache between tests.
    _STATES.clear()
    exts = ["tables", "zensical_m16t"]
    if extra:
        exts += extra
    cfg = {"docs_dir": str(tmp_path), "page_src_override": page_src, "strict": strict}
    return markdown.Markdown(
        extensions=exts, extension_configs={"zensical_m16t": cfg}
    )


def _write(base, rel, text):
    path = base / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    if not text.startswith("---\n"):
        text = "---\nid: TEST-PRD-001\ntype: prd\n---\n" + text
    path.write_text(text, encoding="utf-8")


def test_typed_specification_renders_metadata_at_page_top(tmp_path):
    source = (
        "---\n"
        "id: ORD-PRD-001\n"
        "type: prd\n"
        "status: in-review\n"
        "version: 1.2.3\n"
        "---\n"
        "# Authentication\n"
    )
    _write(tmp_path, "prd/authentication.md", source)
    md = _md(tmp_path, "prd/authentication.md")

    html = md.convert("# Authentication\n")

    metadata = 'class="m16t-document-metadata"'
    assert metadata in html and 'aria-label="Document metadata"' in html
    assert ".m16t-document-metadata__item" in html
    assert html.index(metadata) < html.index("<h1>Authentication</h1>")
    assert (
        '<span class="m16t-document-metadata__label">ID</span>' in html
        and '<code class="m16t-document-metadata__value">ORD-PRD-001</code>' in html
    )
    assert (
        '<span class="m16t-document-metadata__label">STATUS</span>' in html
        and '<code class="m16t-document-metadata__value">in-review</code>' in html
    )
    assert (
        '<span class="m16t-document-metadata__label">VERSION</span>' in html
        and '<code class="m16t-document-metadata__value">1.2.3</code>' in html
    )


def test_untyped_or_unknown_type_does_not_render_specification_metadata(tmp_path):
    source = (
        "---\nid: ENG-ADR-001\ntype: adr\nstatus: draft\nversion: 1.0.0\n---\n# ADR\n"
    )
    _write(tmp_path, "adr/one.md", source)
    md = _md(tmp_path, "adr/one.md")

    html = md.convert("# ADR\n")

    assert "m16t-document-metadata" not in html


# --- definitions --------------------------------------------------------------


def test_definition_renders_anchor_in_table_cell(tmp_path):
    _write(tmp_path, "prd/08.md", "| :rc:CTIA-8.1-001 | text |\n")
    md = _md(tmp_path, "prd/08.md")
    html = md.convert("| :rc:CTIA-8.1-001 | text |\n|--|--|\n| a | b |")
    # Rendered as inline code (`<code>`) so it looks like `CODE`, and is the anchor.
    assert (
        '<code class="ref-code ref-code--rc" id="rc--TEST-PRD-001--CTIA-8.1-001">CTIA-8.1-001</code>'
        in html
    )


def test_definition_outside_supported_placement_stays_literal(tmp_path):
    source = ":rc:CTIA-8.1-001\n: definition description"
    _write(tmp_path, "guide.md", source)
    md = _md(tmp_path, "guide.md", extra=["def_list"])

    html = md.convert(source)

    assert "rc--CTIA-8.1-001" not in html
    assert ":rc:CTIA-8.1-001" in html


def test_both_code_types_render_in_all_supported_placements(tmp_path):
    source = (
        _ADR.format(id="ENG-ADR-001")
        + "| :rc:CTIA-8.1-001 | :dc:D1 |\n"
        + "|---|---|\n"
        + "| value | value |\n\n"
        + "## :rc:CTIA-8.1-002 and :dc:D2\n\n"
        + "- :rc:CTIA-8.1-003 and :dc:D3\n\n"
        + "Paragraph :rc:CTIA-8.1-004 and :dc:D4.\n"
    )
    _write(tmp_path, "adr/1.md", source)
    md = _md(tmp_path, "adr/1.md")

    html = md.convert(source.split("---\n", 2)[2])

    for code in ("CTIA-8.1-001", "CTIA-8.1-002", "CTIA-8.1-003", "CTIA-8.1-004"):
        assert f'id="rc--ENG-ADR-001--{code}"' in html
    for number in range(1, 5):
        assert f'id="dc--ENG-ADR-001--D{number}"' in html


def test_nested_admonition_paragraph_does_not_widen_spec_index_placements(tmp_path):
    body = "!!! note\n    Nested :rc:CTIA-8.1-001 and :dc:D1.\n"
    source = _ADR.format(id="ENG-ADR-001") + body
    _write(tmp_path, "adr/1.md", source)
    md = _md(tmp_path, "adr/1.md", extra=["admonition"])

    html = md.convert(body)

    assert "rc--ENG-ADR-001--CTIA-8.1-001" not in html
    assert "dc--ENG-ADR-001--D1" not in html
    assert ":rc:CTIA-8.1-001" in html
    assert ":dc:D1" in html


def test_loose_list_paragraph_does_not_widen_spec_index_placements(tmp_path):
    source = "- item\n\n    Nested paragraph :rc:CTIA-8.1-001.\n"
    _write(tmp_path, "prd/1.md", source)
    md = _md(tmp_path, "prd/1.md")

    html = md.convert(source)

    assert "rc--CTIA-8.1-001" not in html
    assert ":rc:CTIA-8.1-001" in html


def test_source_occurrence_order_keeps_only_supported_duplicate_placement(tmp_path):
    source = (
        "!!! note\n"
        "    Nested :rc:CTIA-8.1-001 is ignored.\n\n"
        "Top-level :rc:CTIA-8.1-001 is the definition.\n"
    )
    _write(tmp_path, "prd/1.md", source)
    md = _md(tmp_path, "prd/1.md", extra=["admonition"])

    html = md.convert(source)

    assert html.count('id="rc--TEST-PRD-001--CTIA-8.1-001"') == 1
    assert ":rc:CTIA-8.1-001" in html


# --- typed citations ----------------------------------------------------------


def test_typed_requirement_reference_links_cross_page(tmp_path):
    _write(tmp_path, "prd/08.md", "| :rc:CTIA-8.1-001 | text |\n")
    body = "This satisfies :rr:TEST-PRD-001/CTIA-8.1-001 by design."
    _write(tmp_path, "trd/t.md", "---\nid: ENG-TRD-001\ntype: trd\n---\n" + body)
    md = _md(tmp_path, "trd/t.md")
    html = md.convert(body)
    # The citation is a link whose visible text is inline code.
    assert (
        '<a class="ref-ref ref-ref--rc" href="../prd/08.md#rc--TEST-PRD-001--CTIA-8.1-001">'
        "<code>TEST-PRD-001/CTIA-8.1-001</code></a>" in html
    )


def test_every_typed_requirement_reference_is_linked(tmp_path):
    _write(tmp_path, "prd/08.md", ":rc:CTIA-8.1-001\n")
    body = ":rr:TEST-PRD-001/CTIA-8.1-001 here and :rr:TEST-PRD-001/CTIA-8.1-001 again."
    _write(tmp_path, "trd/t.md", "---\nid: ENG-TRD-001\ntype: trd\n---\n" + body)
    md = _md(tmp_path, "trd/t.md")
    html = md.convert(body)
    assert html.count('class="ref-ref ref-ref--rc"') == 2


def test_m16t_table_declarations_render_anchors(tmp_path):
    # Arrange
    source = (
        _PRD.format(id="ENG-PRD-001")
        + "## Requirements\n\n"
        + "| :rt:Code | Requirement |\n|---|---|\n| REQ-001 | Export orders |\n\n"
        + "## Decisions\n\n"
        + "| :dt:Code | Decision |\n|---|---|\n| D1 | Use exports |\n"
    )
    _write(tmp_path, "prd/08.md", source)
    md = _md(tmp_path, "prd/08.md")

    # Act
    html = md.convert(source.split("---\n", 2)[2])

    # Assert
    assert 'id="rc--ENG-PRD-001--REQ-001"' in html
    assert 'id="dc--ENG-PRD-001--D1"' in html


def test_namespaced_requirement_sections_render_anchors(tmp_path):
    # Arrange
    source = (
        _PRD.format(id="ENG-PRD-001")
        + "## :rcs:7.1 - Foundation\n\n"
        + "| :rt:Code | Requirement | Reasoning |\n|---|---|---|\n| REQ-7.1-001 | Export orders | Audits need portability |\n"
    )
    _write(tmp_path, "prd/08.md", source)
    md = _md(tmp_path, "prd/08.md")

    # Act
    html = md.convert(source.split("---\n", 2)[2])

    # Assert
    assert 'id="rc--ENG-PRD-001--REQ-7.1-001"' in html


def test_typed_references_link_to_native_declarations(tmp_path):
    # Arrange
    _write(
        tmp_path,
        "prd/08.md",
        _PRD.format(id="ENG-PRD-001") + ":rc:REQ-001\n",
    )
    _write(
        tmp_path,
        "adr/01.md",
        _ADR.format(id="ENG-ADR-001") + ":dc:D1\n",
    )
    reference = "Implements :rr:ENG-PRD-001/REQ-001 and follows :dr:ENG-ADR-001/D1."
    _write(
        tmp_path,
        "trd/t.md",
        "---\nid: ENG-TRD-001\ntype: trd\n---\n" + reference,
    )
    md = _md(tmp_path, "trd/t.md")

    # Act
    html = md.convert(reference)

    # Assert
    assert 'href="../prd/08.md#rc--ENG-PRD-001--REQ-001"' in html
    assert 'href="../adr/01.md#dc--ENG-ADR-001--D1"' in html


def test_unresolved_typed_reference_raises_under_strict(tmp_path):
    # Arrange
    body = "Implements :rr:REQ-999."
    _write(
        tmp_path,
        "trd/t.md",
        "---\nid: ENG-TRD-001\ntype: trd\n---\n" + body,
    )
    md = _md(tmp_path, "trd/t.md", strict=True)

    # Act
    try:
        md.convert(body)
    except ValueError as error:
        # Assert
        assert ":rr:REQ-999" in str(error)
    else:
        raise AssertionError("strict mode did not reject the unresolved reference")


def test_undefined_bare_token_is_left_alone(tmp_path):
    _write(tmp_path, "prd/08.md", ":rc:CTIA-8.1-001\n")
    md = _md(tmp_path, "trd/t.md")
    html = md.convert("NOPE-999 is not a defined code.")
    assert "ref-ref" not in html
    assert "NOPE-999" in html


def test_definition_page_mentions_link_to_same_page_anchor(tmp_path):
    body = ":rc:CTIA-8.1-001\n\nLater, :rr:CTIA-8.1-001 is cited."
    _write(tmp_path, "prd/08.md", _PRD.format(id="ENG-PRD-001") + body)
    md = _md(tmp_path, "prd/08.md")
    # The definition itself is an anchor; a *separate* typed mention links to it.
    html = md.convert(body)
    assert 'id="rc--ENG-PRD-001--CTIA-8.1-001"' in html  # the definition
    assert 'href="#rc--ENG-PRD-001--CTIA-8.1-001"' in html  # the same-page citation


def test_skips_code_spans_and_headings(tmp_path):
    _write(tmp_path, "prd/08.md", ":rc:CTIA-8.1-001\n")
    md = _md(tmp_path, "trd/t.md")
    html = md.convert("## CTIA-8.1-001\n\nInline `CTIA-8.1-001` code.")
    # No link inside the heading or the inline code span.
    assert "ref-ref" not in html
    assert "<code>CTIA-8.1-001</code>" in html


def test_partial_token_is_not_linked(tmp_path):
    _write(tmp_path, "prd/08.md", ":rc:CTIA-8.1-001\n")
    md = _md(tmp_path, "trd/t.md")
    html = md.convert("The longer code CTIA-8.1-0011 must not match.")
    assert "ref-ref" not in html


# --- examples/comments do not create dangling citations (PR #263 issue #1) ---


def test_example_only_page_does_not_produce_a_dangling_citation(tmp_path):
    # The reviewer's reproduction: a page shows only an *example* of :rc:RC-01
    # in a code span; another page cites RC-01. The citation must not link to a
    # #rc--RC-01 anchor the definition page never emits.
    _write(tmp_path, "def.md", "Example only: `:rc:RC-01` shown here.\n")
    md = _md(tmp_path, "trd/t.md")
    html = md.convert("This satisfies RC-01 by design.")
    assert "ref-ref" not in html  # no citation link was created
    assert "rc--RC-01" not in html  # so no dangling anchor href
    assert "RC-01" in html  # the bare mention is left as prose


def test_fenced_example_and_real_def_do_not_collide_in_render(tmp_path):
    # A fenced example of a code plus a real definition of the same code elsewhere
    # renders the real anchor and links the mention to it — no strict duplicate.
    _write(tmp_path, "guide.md", "```\n:rc:RC-02\n```\n")
    _write(
        tmp_path,
        "prd/08.md",
        _PRD.format(id="ENG-PRD-002") + "The requirement :rc:RC-02 is defined here.\n",
    )
    body = "Implements :rr:ENG-PRD-002/RC-02 fully."
    _write(tmp_path, "trd/t.md", "---\nid: ENG-TRD-001\ntype: trd\n---\n" + body)
    md = _md(tmp_path, "trd/t.md")
    html = md.convert(body)
    assert (
        '<a class="ref-ref ref-ref--rc" href="../prd/08.md#rc--ENG-PRD-002--RC-02">'
        "<code>ENG-PRD-002/RC-02</code></a>" in html
    )


def test_quoted_fence_example_does_not_produce_dangling_citation(tmp_path):
    _write(tmp_path, "example.md", "> ~~~\n> :rc:RC-03\n> ~~~\n")
    md = _md(tmp_path, "trd/t.md", extra=["pymdownx.superfences"], strict=True)

    html = md.convert("This mentions RC-03 as prose.")

    assert "ref-ref" not in html
    assert "rc--RC-03" not in html
    assert "RC-03" in html


def test_invalid_explicit_codes_stay_literal(tmp_path):
    source = (
        _ADR.format(id="ENG-ADR-001")
        + "Invalid :rc:REQ-1 and :rc:RC-1 and :dc:DECISION-1 and :dc:D1.1.\n"
    )
    _write(tmp_path, "adr/1.md", source)
    md = _md(tmp_path, "adr/1.md")

    html = md.convert(source.split("---\n", 2)[2])

    assert "ref-code ref-code--" not in html
    for marker in (":rc:REQ-1", ":rc:RC-1", ":dc:DECISION-1", ":dc:D1.1"):
        assert marker in html


def test_partial_local_id_adoption_cannot_hijack_another_document(tmp_path):
    # BR-01 is document-local and deliberately outside the closed rc grammar. A
    # stray marker in one BRD must not turn the other BRD's bare BR-01 into a
    # cross-document link to an unrelated requirement.
    toy = "| ID | Requirement |\n| -- | -- |\n| :rc:BR-01 | Toy requirement |\n"
    web = "| ID | Requirement |\n| -- | -- |\n| BR-01 | Web requirement |\n"
    _write(
        tmp_path,
        "product/toy/brd/index.md",
        _PRD.format(id="TOY-BRD-001").replace("type: prd", "type: brd") + toy,
    )
    _write(
        tmp_path,
        "product/zoleo-web/brd/index.md",
        _PRD.format(id="WEB-BRD-001").replace("type: prd", "type: brd") + web,
    )
    md = _md(tmp_path, "product/zoleo-web/brd/index.md", strict=True)

    html = md.convert(web)

    assert "rc--TOY-BRD-001--BR-01" not in html
    assert "ref-ref" not in html
    assert "BR-01" in html


def test_complete_local_id_adoption_does_not_create_a_global_duplicate(tmp_path):
    # Even if two authors mistakenly mark their local BR-01 rows, strict mode
    # must not register globally competing definitions. The unsupported markers
    # stay literal; authoring guidance requires leaving these IDs unmarked.
    toy = "| ID | Requirement |\n| -- | -- |\n| :rc:BR-01 | Toy requirement |\n"
    web = "| ID | Requirement |\n| -- | -- |\n| :rc:BR-01 | Web requirement |\n"
    _write(
        tmp_path,
        "product/toy/brd/index.md",
        _PRD.format(id="TOY-BRD-002").replace("type: prd", "type: brd") + toy,
    )
    _write(
        tmp_path,
        "product/zoleo-web/brd/index.md",
        _PRD.format(id="WEB-BRD-002").replace("type: prd", "type: brd") + web,
    )
    md = _md(tmp_path, "product/toy/brd/index.md", strict=True)

    html = md.convert(toy)

    assert "rc--TOY-BRD-002--BR-01" not in html
    assert "ref-ref" not in html
    assert ":rc:BR-01" in html


def test_terminal_document_definition_stays_literal(tmp_path):
    source = "---\nid: X-PRD-009\ntype: prd\nstatus: superseded\n---\n:rc:RC-01\n"
    _write(tmp_path, "prd/old.md", source)
    md = _md(tmp_path, "prd/old.md")

    html = md.convert(":rc:RC-01")

    assert "rc--X-PRD-009--RC-01" not in html
    assert ":rc:RC-01" in html


# --- decision codes are define-only ------------------------------------------


_ADR = "---\nid: {id}\ntype: adr\n---\n"


def test_decision_sigil_anchor_is_document_qualified(tmp_path):
    _write(tmp_path, "adr/1.md", _ADR.format(id="ENG-ADR-001") + ":dc:D1\n")
    md = _md(tmp_path, "adr/1.md")
    html = md.convert(":dc:D1 defines it; a bare D1 is not auto-linked.")
    # Anchor carries the doc id; the visible text stays the short code.
    assert (
        '<code class="ref-code ref-code--dc" id="dc--ENG-ADR-001--D1">D1</code>' in html
    )
    assert "ref-ref" not in html  # a bare "D1" is NOT auto-linked


def test_decision_sigil_outside_adr_or_amendment_stays_literal(tmp_path):
    source = "---\nid: EXAMPLE-PRD-001\ntype: prd\n---\n:dc:D1\n"
    _write(tmp_path, "prd/1.md", source)
    md = _md(tmp_path, "prd/1.md")

    html = md.convert(":dc:D1")

    assert 'id="dc--EXAMPLE-PRD-001--D1"' in html


def test_explicit_decision_marker_in_heading_gets_an_anchor(tmp_path):
    body = "### :dc:D1: Multi-language support"
    _write(tmp_path, "adr/1.md", _ADR.format(id="ENG-ADR-001") + body + "\n")
    md = _md(tmp_path, "adr/1.md")

    html = md.convert(body)

    assert 'id="dc--ENG-ADR-001--D1"' in html


def test_unmarked_decision_heading_does_not_get_an_anchor(tmp_path):
    body = "### D1: Multi-language support"
    _write(tmp_path, "adr/1.md", _ADR.format(id="ENG-ADR-001") + body + "\n")
    md = _md(tmp_path, "adr/1.md")

    html = md.convert(body)

    assert "dc--ENG-ADR-001--D1" not in html
    assert body.removeprefix("### ") in html


def test_blockquoted_explicit_decision_heading_does_not_get_an_anchor(tmp_path):
    body = "> ### :dc:D1: Quoted decision\n"
    _write(tmp_path, "adr/1.md", _ADR.format(id="ENG-ADR-001") + body)
    md = _md(tmp_path, "adr/1.md")

    html = md.convert(body)

    assert "dc--ENG-ADR-001--D1" not in html
    assert ":dc:D1" in html


def test_terminal_document_explicit_decision_heading_does_not_get_an_anchor(tmp_path):
    source = (
        "---\n"
        "id: ENG-ADR-001\n"
        "type: adr\n"
        "status: rejected\n"
        "---\n"
        "### :dc:D1: Rejected decision\n"
    )
    _write(tmp_path, "adr/1.md", source)
    md = _md(tmp_path, "adr/1.md")

    html = md.convert("### :dc:D1: Rejected decision")

    assert "dc--ENG-ADR-001--D1" not in html
    assert ":dc:D1" in html


# --- decision references ------------------------------------------------------


def _defining_adr(tmp_path):
    _write(tmp_path, "adr/1.md", _ADR.format(id="ENG-ADR-001") + ":dc:D1 here.\n")


def _write_trd_reference(tmp_path, body):
    _write(
        tmp_path,
        "trd/t.md",
        _PRD.format(id="ENG-TRD-001").replace("type: prd", "type: trd") + body,
    )


def test_decision_reference_links_cross_page(tmp_path):
    _defining_adr(tmp_path)
    body = "Per :dr:ENG-ADR-001/D1 we run our own compute."
    _write_trd_reference(tmp_path, body)
    md = _md(tmp_path, "trd/t.md")
    html = md.convert(body)
    assert 'href="../adr/1.md#dc--ENG-ADR-001--D1"' in html


def test_decision_reference_is_not_linked_inside_inline_code(tmp_path):
    _defining_adr(tmp_path)
    body = "See `:dr:ENG-ADR-001/D1` for the rationale."
    _write_trd_reference(tmp_path, body)
    md = _md(tmp_path, "trd/t.md")
    html = md.convert(body)
    assert "ref-ref" not in html
    assert ":dr:ENG-ADR-001/D1" in html


@pytest.mark.parametrize("opening", ["!!! note", "!!!note", "??? note", "???+ warning", '??? "Title only"'])
def test_ensure_typed_references_link_inside_admonitions(tmp_path, opening):
    """
    Given local and cross-page requirements and a decision inside an admonition,
    When Markdown renders ordinary or collapsible admonitions,
    Then every live reference links to its declaration, including repeated targets.
    """
    # Arrange
    _defining_adr(tmp_path)
    _write(tmp_path, "prd/source.md", _PRD.format(id="ENG-PRD-001") + ":rc:REQ-001\n")
    body = (
        ":rc:REQ-002\n\n"
        f"{opening}\n"
        "    Local :rr:REQ-002 and cross-page :rr:ENG-PRD-001/REQ-001.\n\n"
        "    - Follow **this** :dr:ENG-ADR-001/D1.\n"
        "    - Repeat :rr:ENG-PRD-001/REQ-001.\n"
    )
    _write_trd_reference(tmp_path, body)
    md = _md(tmp_path, "trd/t.md", extra=["admonition", "pymdownx.details"], strict=True)

    # Act
    html = md.convert(body)

    # Assert
    assert 'href="#rc--ENG-TRD-001--REQ-002"' in html
    assert html.count('href="../prd/source.md#rc--ENG-PRD-001--REQ-001"') == 2
    assert 'href="../adr/1.md#dc--ENG-ADR-001--D1"' in html
    assert ":rr:" not in html and ":dr:" not in html


@pytest.mark.parametrize("marker", [":rr:REQ-999", ":dr:ENG-ADR-999/D9"])
def test_ensure_unresolved_admonition_references_fail_strict_rendering(tmp_path, marker):
    """
    Given an unresolved typed reference inside an admonition,
    When strict Markdown rendering runs,
    Then the reference is diagnosed instead of silently remaining literal.
    """
    # Arrange
    body = f"!!! warning\n    Missing {marker}.\n"
    _write_trd_reference(tmp_path, body)
    md = _md(tmp_path, "trd/t.md", extra=["admonition"], strict=True)

    # Act
    with pytest.raises(ValueError) as error:
        md.convert(body)

    # Assert
    assert marker in str(error.value)


def test_ensure_nested_admonitions_link_only_live_references(tmp_path):
    """
    Given nested admonitions with repeated references and protected examples,
    When Markdown renders lists, tables, and fenced examples,
    Then only live occurrences become links and declarations remain literal.
    """
    # Arrange
    _defining_adr(tmp_path)
    body = (
        "!!! note\n"
        "    Protected `:dr:ENG-ADR-001/D1`.\n\n"
        "    ```markdown\n"
        "    :dr:ENG-ADR-001/D1\n"
        "    !!! warning\n"
        "        :dr:ENG-ADR-001/D1\n"
        "    ```\n\n"
        "    ???+ tip\n"
        "        - Follow :dr:ENG-ADR-001/D1.\n\n"
        "    | Reference | Meaning |\n"
        "    |---|---|\n"
        "    | :dr:ENG-ADR-001/D1 | Decision |\n\n"
        "    Not a declaration: :rc:REQ-001.\n\n"
        "Outside: :dr:ENG-ADR-001/D1.\n"
    )
    _write_trd_reference(tmp_path, body)
    md = _md(
        tmp_path, "trd/t.md",
        extra=["admonition", "pymdownx.details", "pymdownx.superfences"], strict=True,
    )

    # Act
    html = md.convert(body)

    # Assert
    assert html.count('href="../adr/1.md#dc--ENG-ADR-001--D1"') == 3
    assert ":rc:REQ-001" in html
    assert 'id="rc--ENG-TRD-001--REQ-001"' not in html
    assert "<code>:dr:ENG-ADR-001/D1</code>" in html


def test_decision_reference_links_to_explicit_heading(tmp_path):
    _write(
        tmp_path,
        "adr/1.md",
        _ADR.format(id="ENG-ADR-001") + "### :dc:D2: Workspace layout\n",
    )
    body = "As set by :dr:ENG-ADR-001/D2."
    _write_trd_reference(tmp_path, body)
    md = _md(tmp_path, "trd/t.md")
    html = md.convert(body)
    assert 'href="../adr/1.md#dc--ENG-ADR-001--D2"' in html


def test_unresolved_decision_reference_is_left_as_text_when_not_strict(tmp_path):
    body = "A missing :dr:ENG-ADR-999/D9 reference."
    _write_trd_reference(tmp_path, body)
    md = _md(tmp_path, "trd/t.md")
    html = md.convert(body)
    assert "ref-ref" not in html
    assert ":dr:ENG-ADR-999/D9" in html


def test_unresolved_decision_reference_raises_under_strict(tmp_path):
    body = "A missing :dr:ENG-ADR-999/D9 reference."
    _write_trd_reference(tmp_path, body)
    md = _md(tmp_path, "trd/t.md", strict=True)
    try:
        md.convert(body)
    except ValueError as error:
        assert ":dr:ENG-ADR-999/D9" in str(error)
    else:
        raise AssertionError("strict mode did not reject the unresolved decision")


# --- collision ----------------------------------------------------------------


def test_does_not_collide_with_emoji(tmp_path):
    _write(tmp_path, "prd/08.md", ":rc:CTIA-8.1-001\n")
    md = _md(tmp_path, "prd/08.md", extra=["pymdownx.emoji"])
    html = md.convert("def :rc:CTIA-8.1-001 and a :smile: emoji")
    assert 'id="rc--TEST-PRD-001--CTIA-8.1-001"' in html
    assert "smile" in html and "<img" in html
