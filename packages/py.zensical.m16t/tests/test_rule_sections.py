"""Section identity and hierarchy integration through the real native binding."""
from __future__ import annotations

import subprocess
import sys

import markdown
import pytest

from conftest import FIXTURES
from test_site import Document
from zensical_m16t import native


def render(root, *, strict=True, slugify=None):
    parser = markdown.Markdown(
        extensions=["tables", "fenced_code", "attr_list", "admonition", "pymdownx.details", "md_in_html", "toc", "zensical_m16t"],
        extension_configs={
            "zensical_m16t": {"docs_dir": str(root), "page_src_override": "sections.md", "strict": strict},
            "toc": {"permalink": True, **({"slugify": slugify} if slugify else {})},
        },
    )
    output = parser.convert((root / "sections.md").read_text(encoding="utf-8"))
    return parser, Document(output)


@pytest.mark.parametrize("kind", ["guide-eng", "guide-design"])
def test_ensure_guideline_sections_have_stable_distinct_anchors(guideline_sources, kind):
    """Given coded nested sections, When rendered, Then anchors, accessible badges, hierarchy and TOC agree."""
    # Arrange
    root = guideline_sources
    path = root / "sections.md"
    path.write_text(path.read_text().replace("type: guide-eng", f"type: {kind}"))
    # Act
    parser, page = render(root)
    document = native.parse_document("sections.md", path.read_text())
    # Assert
    assert [section["code"] for section in document["rule_sections"]] == ["1", "1.1", "1.2", "2", "11"]
    for code in ["1", "1.1", "1.2", "2", "11"]:
        heading = page.by_id(f"rcs-{code}")
        badge = next(heading.elements("code"))
        assert badge.text == code
        assert badge.attrs["aria-label"] == f"Rule Code Section {code}"
        assert any(node.attrs.get("href") == f"#rcs-{code}" for node in heading.elements("a"))
        assert f'href="#rcs-{code}"' in parser.toc
    assert page.by_id("rcs-1.1").tag == "h3"
    assert page.by_id("rc--GUIDE-SECTIONS-SAMPLE--R001").text == "R001"
    assert not any(node.attrs.get("id") == "rcs-99" for node in page.root.elements())
    assert any(":rcs:99 - Example only" in node.text for node in page.root.elements("pre"))
    ids = [node.attrs["id"] for node in page.root.elements() if "id" in node.attrs]
    assert len(ids) == len(set(ids))


def test_ensure_title_edits_and_custom_slugifiers_do_not_change_section_identity(guideline_sources):
    """Given existing section links, When titles change and a custom TOC slugifier runs, Then coded anchors stay stable."""
    # Arrange
    root = guideline_sources
    render(root)
    path = root / "sections.md"
    path.write_text(path.read_text().replace("1.1 - Descriptions", "1.1 - Better **descriptions**") + "\n[Descriptions](#rcs-1.1)\n")
    # Act
    parser, page = render(root, slugify=lambda _value, _separator: "custom")
    # Assert
    heading = page.by_id("rcs-1.1")
    assert "Better descriptions" in heading.text
    assert next(heading.elements("strong")).text == "descriptions"
    assert page.by_id("rc--GUIDE-SECTIONS-SAMPLE--R001").text == "R001"
    assert 'href="#rcs-1.1"' in parser.toc
    assert any(node.attrs.get("href") == "#rcs-1.1" and node.text == "Descriptions" for node in page.root.elements("a"))


@pytest.mark.parametrize("attribute,valid", [("rcs-1.1", True), ("different-section", False)])
def test_ensure_authored_section_ids_must_match_the_canonical_code(guideline_sources, attribute, valid):
    """Given a custom section ID, When rendered strictly, Then matching IDs work and conflicting IDs fail visibly."""
    # Arrange
    root = guideline_sources
    path = root / "sections.md"
    path.write_text(path.read_text().replace("1.1 - Descriptions", f"1.1 - Descriptions {{#{attribute}}}"))
    # Act / Assert
    if valid:
        _, page = render(root)
        assert page.by_id("rcs-1.1").tag == "h3"
    else:
        with pytest.raises(ValueError, match="conflicting heading ID"):
            render(root)


def test_ensure_section_anchor_collisions_do_not_reassign_other_headings(guideline_sources):
    """Given an unrelated authored canonical ID, When a section would collide, Then strict rendering fails instead of duplicating IDs."""
    # Arrange
    root = guideline_sources
    path = root / "sections.md"
    path.write_text(path.read_text() + "\n## Other {#rcs-1.1}\n")
    # Act / Assert
    with pytest.raises(ValueError, match="conflicting heading ID"):
        render(root)


def test_ensure_nonstrict_conflicts_keep_authored_ids_and_report_the_problem(guideline_sources, caplog):
    """Given a conflicting custom ID in non-strict mode, When rendered, Then it is preserved and the missing canonical target is reported."""
    # Arrange
    root = guideline_sources
    path = root / "sections.md"
    path.write_text(path.read_text().replace("1.1 - Descriptions", "1.1 - Descriptions {#authored}"))
    # Act
    _, page = render(root, strict=False)
    # Assert
    assert page.by_id("authored").tag == "h3"
    assert not any(node.attrs.get("id") == "rcs-1.1" for node in page.root.elements())
    assert "conflicting heading ID" in caplog.text


@pytest.mark.parametrize("heading", [":rcs:bad - Title", ":rcs:1 - <!-- No title -->", ":rcs:1 - {#rcs-1}"])
def test_ensure_invalid_sections_fail_strict_rendering(guideline_sources, heading):
    """Given malformed section metadata, When rendered strictly, Then native guideline diagnostics stop the build."""
    # Arrange
    root = guideline_sources
    path = root / "sections.md"
    path.write_text(path.read_text().replace(":rcs:1 - Test documentation", heading))
    # Act / Assert
    with pytest.raises(ValueError, match="invalid-rule-section"):
        render(root)


def test_ensure_matching_protected_examples_never_acquire_section_identity(guideline_sources):
    """Given protected examples repeating a real code, When rendered, Then only the Core-approved heading receives the canonical anchor."""
    # Arrange
    root = guideline_sources
    path = root / "sections.md"
    examples = (
        "## \\:rcs:1 - Test documentation\n\n"
        "> ## :rcs:1 - Test documentation\n\n"
        "!!! note\n    ## :rcs:1 - Test documentation\n\n"
        "??? note\n    ## :rcs:1 - Test documentation\n\n"
        '<div markdown="1">\n## :rcs:1 - Test documentation\n</div>\n\n'
    )
    path.write_text(path.read_text().replace("# Guideline sections\n\n", "# Guideline sections\n\n" + examples))
    before = path.read_text()
    # Act
    _, page = render(root)
    # Assert
    assert sum(node.attrs.get("id") == "rcs-1" for node in page.root.elements()) == 1
    assert sum(":rcs:1 - Test documentation" in node.text for node in page.root.elements("h2")) >= 4
    assert "M16TSECTION" not in page.root.text
    assert path.read_text() == before


def test_ensure_sections_and_terms_share_utf8_crlf_source_projection(guideline_sources):
    """Given a term reference in a Unicode coded heading, When both marker families render together, Then their original source ranges remain aligned."""
    # Arrange
    root = guideline_sources
    (root / "concepts.md").write_text("## :td:sample.guideline.fixture Test concept\n\nA concept owned only by this test fixture.\n", encoding="utf-8")
    path = root / "sections.md"
    path.write_bytes(path.read_text(encoding="utf-8").replace("## :rcs:1 - Test documentation", "  ## :rcs:1 - Café :tr:sample.guideline.fixture").replace("\n", "\r\n").encode("utf-8"))
    before = path.read_bytes()
    # Act
    parser, page = render(root)
    # Assert
    heading = page.by_id("rcs-1")
    assert "Café Test concept" in heading.text
    assert any(node.has_class("m16t-term-reference") and "concepts.md#td--sample.guideline.fixture" in node.attrs.get("href", "") for node in heading.elements("a"))
    assert 'href="#rcs-1"' in parser.toc
    assert "M16TSECTION" not in page.root.text
    assert "M16TTERM" not in page.root.text
    assert path.read_bytes() == before


def test_ensure_unmatched_input_does_not_borrow_section_identity(guideline_sources):
    """Given input unrelated to the configured page source, When source projection runs, Then it rejects unverified section identities."""
    # Arrange
    root = guideline_sources
    parser = markdown.Markdown(extensions=["zensical_m16t"], extension_configs={
        "zensical_m16t": {"docs_dir": str(root), "page_src_override": "sections.md", "strict": True},
    })
    # Act / Assert
    with pytest.raises(ValueError, match="cannot project authored marker positions"):
        parser.convert("## :rcs:1 - Test documentation\n")


@pytest.mark.parametrize("scheme", ["default", "slate"])
def test_ensure_real_zensical_rule_section_links_resolve(tmp_path, scheme):
    """Given a real site with nested coded sections and a cross-page section link, When built, Then stable anchors and rule targets survive host rewriting."""
    # Arrange
    docs = tmp_path / "docs"
    docs.mkdir()
    (docs / "sections.md").write_text((FIXTURES / "sections.md").read_text())
    (docs / "index.md").write_text("# Sections\n\n[Descriptions](sections.md#rcs-1.1)\n")
    (tmp_path / "zensical.toml").write_text(
        '[project]\nsite_name = "Guideline sections"\n'
        f'[project.theme.palette]\nscheme = "{scheme}"\n'
        '[project.markdown_extensions.attr_list]\n'
        '[project.markdown_extensions.pymdownx.superfences]\n'
        '[project.markdown_extensions.zensical_m16t]\nstrict = true\n'
    )
    # Act
    result = subprocess.run([sys.executable, "-m", "zensical", "build", "--clean", "--strict"], cwd=tmp_path, capture_output=True, text=True, timeout=120)
    # Assert
    assert result.returncode == 0, result.stdout + result.stderr
    page = Document((tmp_path / "site/sections/index.html").read_text())
    home = Document((tmp_path / "site/index.html").read_text())
    assert page.by_id("rcs-1.1").tag == "h3"
    assert page.by_id("rc--GUIDE-SECTIONS-SAMPLE--R001").text == "R001"
    assert any(node.attrs.get("href", "").endswith("sections/#rcs-1.1") for node in home.root.elements("a"))
    assert (docs / "sections.md").read_text() == (FIXTURES / "sections.md").read_text()
