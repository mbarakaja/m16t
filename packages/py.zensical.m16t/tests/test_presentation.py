from __future__ import annotations

import xml.etree.ElementTree as ET

import markdown
import pytest
from markdown.extensions.toc import slugify
from zensical_m16t import native
from zensical_m16t.index import build_index
from zensical_m16t.runtime import _STATES


@pytest.fixture
def render_page(tmp_path):
    """Render genuine source files with an isolated workspace index."""
    _STATES.clear()

    def render(body, *, metadata="", config=None, toc=None, with_toc=True):
        path = tmp_path / "guide.md"
        path.write_text(metadata + body, encoding="utf-8")
        extensions = ["tables", "attr_list", "fenced_code", "zensical_m16t"]
        if with_toc:
            extensions.append("toc")
        md = markdown.Markdown(
            extensions=extensions,
            extension_configs={
                "zensical_m16t": {
                    "docs_dir": str(tmp_path), "page_src_override": "guide.md",
                    **(config or {}),
                },
                "toc": toc or {},
            },
        )
        output = md.convert(body)
        return md, ET.fromstring(f"<root>{output}</root>"), output

    yield render
    _STATES.clear()


@pytest.mark.parametrize("level", range(1, 7))
@pytest.mark.parametrize("separator", [" ", " - "])
def test_ensure_heading_prefix_is_code_and_title_stays_outside(render_page, level, separator):
    """Given either display form, when a heading renders, then its prefix, ID and TOC agree."""
    # Arrange
    source = f"{'#' * level} :rcs:3.1{separator}The Title\n"

    # Act
    md, root, _ = render_page(source)

    # Assert
    heading = root.find(f"h{level}")
    assert ET.tostring(heading, encoding="unicode").strip() == (
        f'<h{level} id="rcs-31-the-title"><code class="ref-code ref-code--rcs">'
        f'3.1</code>{separator}The Title</h{level}>'
    )
    assert md.toc_tokens[0]["id"] == heading.attrib["id"]
    assert md.toc_tokens[0]["name"] == f"3.1{separator}The Title"
    assert ":rcs:" not in md.toc


@pytest.mark.parametrize("title", [
    "*The* **Title** with `code` and [a link](https://example.com)",
    "*Entire title*", "`Entire title`", "[Entire title](https://example.com)",
])
def test_ensure_heading_title_markup_survives(render_page, title):
    """Given title markup and attributes, when formatted, then only the prefix is replaced."""
    # Arrange
    source = f"### :rcs:3.1 {title} {{: .section data-kind=example }}\n"

    # Act
    _, root, _ = render_page(source)

    # Assert
    heading = root.find("h3")
    assert heading.attrib["class"] == "section"
    assert heading.attrib["data-kind"] == "example"
    assert heading[0].tag == "code" and heading[0].text == "3.1"
    if "*" in title:
        assert heading.find("em") is not None
    if "**" in title:
        assert heading.find("strong") is not None
    if "`" in title:
        assert any(node.text in {"code", "Entire title"} for node in heading.findall("code"))
    if "[" in title:
        assert heading.find("a").attrib["href"] == "https://example.com"


@pytest.mark.parametrize("label", [
    ":rcs:Title", ":rcs:3. Title", ":rcs:3..1 Title", ":rcs:3.a Title",
    ":rcs:-3 Title", ":rcs:3.1", ":rcs:3.1 -", ":rcs:3.1 -   ",
    "Before :rcs:3.1 The Title", ":rcs: 3.1 The Title",
])
def test_ensure_malformed_or_nonleading_headings_stay_literal(render_page, label):
    """Given invalid display syntax, when rendered, then literal text is not converted."""
    # Arrange
    source = f"### {label}\n"

    # Act
    _, root, _ = render_page(source)

    # Assert
    heading = root.find("h3")
    assert "".join(heading.itertext()) == label.rstrip()
    assert heading.find("code") is None
    assert root.findall("style") == []


@pytest.mark.parametrize("label,tag", [
    ("`:rcs:3.1 The Title`", "code"),
    ("[:rcs:3.1 The Title](https://example.com)", "a"),
    ("**:rcs:3.1 The Title**", "strong"),
])
def test_ensure_markers_in_heading_children_are_protected(render_page, label, tag):
    """Given a marker inside inline markup, when rendered, then that markup remains literal."""
    # Arrange
    source = f"### {label}\n"

    # Act
    _, root, _ = render_page(source)

    # Assert
    child = root.find(f"h3/{tag}")
    assert child.text == ":rcs:3.1 The Title"
    assert "ref-code--rcs" not in child.attrib.get("class", "")


@pytest.mark.parametrize("marker,kind,letter", [(":rt:Code", "rt", "R"), (":dt:Code", "dt", "D")])
def test_ensure_only_exact_first_table_header_gets_a_badge(render_page, marker, kind, letter):
    """Given markers in multiple positions, when rendered, then only the first header is decorated."""
    # Arrange
    source = f"| {marker} | {marker} |\n|---|---|\n| {marker} | Value |\n\nOutside {marker}.\n"

    # Act
    _, root, _ = render_page(source)

    # Assert
    headers = root.findall("table/thead/tr/th")
    assert ET.tostring(headers[0], encoding="unicode").strip() == (
        f'<th><code class="ref-code ref-code--{kind}">{letter}</code> Code</th>'
    )
    assert headers[1].text == marker and len(headers[1]) == 0
    assert root.find("table/tbody/tr/td").text == marker
    assert root.find("p").text == f"Outside {marker}."


@pytest.mark.parametrize("header", [
    "`:rt:Code`", "[:dt:Code](https://example.com)", "**:rt:Code**",
    ":rt:Code suffix", "prefix :dt:Code", ":rt:code", ":rt:Other",
])
def test_ensure_protected_or_nonexact_headers_are_unchanged(render_page, header):
    """Given a nonliteral or nonexact marker, when rendered, then no kind badge is created."""
    # Arrange
    source = f"| {header} | Description |\n|---|---|\n| value | text |\n"

    # Act
    _, root, _ = render_page(source)

    # Assert
    cell = root.find("table/thead/tr/th")
    assert not any("ref-code--" in node.attrib.get("class", "") for node in cell.iter())
    assert "".join(cell.itertext()).strip() in {
        header, ":rt:Code", ":dt:Code",
    }


def test_ensure_protected_examples_and_invisible_titles_are_not_consumed(render_page):
    """Given examples and a comment-only title, when rendered, then only the real heading changes."""
    # Arrange
    source = (
        "### :rcs:3.1 Real Title\n\n### :rcs:3.2 <!-- No title -->\n\n"
        "Prose :rcs:3.1 Example, :rt:Code and :dt:Code.\n\n"
        "`:rcs:3.1 Inline` and [:rt:Code](https://example.com).\n\n"
        "```markdown\n### :rcs:3.1 Fenced\n| :rt:Code | :dt:Code |\n```\n\n"
        "<!-- :rcs:3.1 Comment :rt:Code :dt:Code -->\n"
    )

    # Act
    _, root, output = render_page(source)

    # Assert
    assert root.findall("h3")[0].find("code").text == "3.1"
    assert root.findall("h3")[1].find("code") is None
    assert root.find("pre/code").text == "### :rcs:3.1 Fenced\n| :rt:Code | :dt:Code |\n"
    assert root.find("p").text == "Prose :rcs:3.1 Example, :rt:Code and :dt:Code."
    assert root.find("p/code").text == ":rcs:3.1 Inline"
    assert root.find("p/a").text == ":rt:Code"
    assert "<!-- :rcs:3.1 Comment :rt:Code :dt:Code -->" in output


def test_ensure_explicit_and_colliding_ids_match_navigation_and_permalinks(render_page):
    """Given authored and colliding IDs, when rendered, then generated links reach unique headings."""
    # Arrange
    source = (
        "### Reserved {#rcs-31-the-title}\n\n"
        "### :rcs:3.1 The Title {#chosen data-toc-label='Authored label'}\n\n"
        "### :rcs:3.1 The Title\n\n### :rcs:3.1 The Title\n\n### Ordinary title\n"
    )

    # Act
    md, root, _ = render_page(source, toc={"permalink": "¶"})

    # Assert
    expected = ["rcs-31-the-title", "chosen", "rcs-31-the-title_1", "rcs-31-the-title_2", "ordinary-title"]
    assert [h.attrib["id"] for h in root.findall("h3")] == expected
    for heading, identifier in zip(root.findall("h3"), expected, strict=True):
        assert heading.find("a[@class='headerlink']").attrib["href"] == f"#{identifier}"
        assert f'href="#{identifier}"' in md.toc
    assert md.toc_tokens[1]["name"] == "Authored label"
    assert ":rcs:" not in md.toc


def test_ensure_configured_slug_rules_are_respected(render_page):
    """Given custom TOC slug rules, when rendered, then section IDs use those rules."""
    # Arrange
    def visible_slug(value, separator):
        return slugify(value, separator).upper()

    source = "### :rcs:3.1 Café Title\n\n### :rcs:3.1 Café Title\n"

    # Act
    _, root, _ = render_page(source, toc={"slugify": visible_slug, "separator": "_"})

    # Assert
    assert [h.attrib["id"] for h in root.findall("h3")] == [
        "rcs-31_CAFE_TITLE", "rcs-31_CAFE_TITLE_1",
    ]


def test_ensure_section_ids_do_not_steal_earlier_heading_fragments(render_page):
    """Given an earlier ordinary heading, when a section slug collides, then only the later ID gains a suffix."""
    # Arrange
    source = "### rcs-31-the-title\n\n### :rcs:3.1 The Title\n"

    # Act
    _, root, _ = render_page(source)

    # Assert
    assert [heading.attrib["id"] for heading in root.findall("h3")] == [
        "rcs-31-the-title", "rcs-31-the-title_1",
    ]


def test_ensure_headings_without_toc_still_get_ids(render_page):
    """Given no TOC extension, when headings render, then only marked headings receive generated IDs."""
    # Arrange
    source = "## Ordinary\n\n### :rcs:3.1 The Title\n"

    # Act
    _, root, _ = render_page(source, with_toc=False)

    # Assert
    assert "id" not in root.find("h2").attrib
    assert root.find("h3").attrib["id"] == "rcs-31-the-title"
    assert root.find("h3/code").text == "3.1"


def test_ensure_table_anchors_and_core_results_survive_presentation(render_page, tmp_path):
    """Given declarations and typed links, when badges render, then source, semantics and targets stay intact."""
    # Arrange
    metadata = (
        "---\nid: ENG-PRD-001\ntype: prd\ntitle: Requirements\nversion: 1.0.0\n"
        "owner: engineering\nupdated_at: 2026-10-18T00:00:00\nstatus: draft\n---\n"
    )
    body = (
        "## :rcs:7.1 - Foundation\n\n"
        "| :rt:Code | Requirement | Reasoning |\n|---|---|---|\n"
        "| REQ-7.1-001 | Export orders | Portability |\n\n## Decisions\n\n"
        "| :dt:Code | Decision |\n|---|---|\n| D1 | Use exports |\n\n"
        "Satisfies :rr:ENG-PRD-001/REQ-7.1-001 and :dr:ENG-PRD-001/D1.\n"
    )
    source = tmp_path / "guide.md"
    source.write_text(metadata + body, encoding="utf-8")
    before = native.parse_document("guide.md", metadata + body)
    before_index = build_index(str(tmp_path))

    # Act
    _, root, _ = render_page(body, metadata=metadata)

    # Assert
    assert source.read_text(encoding="utf-8") == metadata + body
    assert native.parse_document("guide.md", source.read_text(encoding="utf-8")) == before
    assert build_index(str(tmp_path)) == before_index
    for kind, code in [("rc", "REQ-7.1-001"), ("dc", "D1")]:
        identifier = f"{kind}--ENG-PRD-001--{code}"
        assert root.find(f".//code[@id='{identifier}']") is not None
        assert root.find(f".//a[@class='ref-ref ref-ref--{kind}']").attrib["href"] == f"#{identifier}"
    assert root.find(".//th/code[@class='ref-code ref-code--rt']").text == "R"
    assert root.find(".//th/code[@class='ref-code ref-code--dt']").text == "D"


@pytest.mark.parametrize("typed", [False, True])
@pytest.mark.parametrize("css", [False, True])
def test_ensure_style_configuration_applies_once_per_document(render_page, typed, css):
    """Given typed or ordinary pages and CSS settings, when badges render, then styles follow that setting."""
    # Arrange
    metadata = "---\nid: ENG-PRD-001\ntype: prd\n---\n" if typed else ""
    body = "### :rcs:3.1 Title\n\n| :rt:Code | Requirement |\n|---|---|\n| REQ-001 | Export |\n"

    # Act
    _, root, _ = render_page(body, metadata=metadata, config={"css": css})

    # Assert
    assert len(root.findall("style")) == int(css)
    assert root.find("h3/code").text == "3.1"
    assert (root.find("div[@class='m16t-document-metadata']") is not None) == typed


def test_ensure_markdown_reuse_does_not_suppress_or_leak_styles(render_page):
    """Given a reused Markdown instance, when reset, then each styled document gets its own single stylesheet."""
    # Arrange
    md, first, _ = render_page("### :rcs:3.1 First\n")

    # Act
    second = ET.fromstring(f"<root>{md.reset().convert('### :rcs:3.2 Second')}</root>")
    plain = ET.fromstring(f"<root>{md.reset().convert('Ordinary prose.')}</root>")

    # Assert
    assert len(first.findall("style")) == len(second.findall("style")) == 1
    assert second.find("h3/code").text == "3.2"
    assert plain.findall("style") == []
