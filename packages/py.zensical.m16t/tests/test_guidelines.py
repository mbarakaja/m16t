"""Real Core/Markdown/Zensical integration for project-owned guideline identities."""
from __future__ import annotations

import json
import shutil
import subprocess
import sys

import markdown
import pytest

from zensical_m16t import native
from zensical_m16t.index import build_index
from conftest import FIXTURES
from test_site import Document


@pytest.mark.parametrize("code,valid", [("R001", True), ("R1000", True), ("R000", False), ("R01", False), ("r001", False)])
def test_ensure_rule_scan_uses_the_native_grammar(code, valid):
    """Given rule-code candidates, When compatibility discovery runs, Then it agrees with Core grammar."""
    # Arrange
    from zensical_m16t.scan import discover_definitions
    source = f"## :rc:{code} Rule\n"
    # Act
    definitions = discover_definitions(source, ("rc",))
    # Assert
    assert bool(definitions) is valid


def render(root, path):
    source = (root / path).read_text()
    parser = markdown.Markdown(
        extensions=["tables", "fenced_code", "toc", "zensical_m16t"],
        extension_configs={"zensical_m16t": {
            "docs_dir": str(root), "page_src_override": path, "strict": True,
        }},
    )
    return Document(parser.convert(source))


@pytest.mark.parametrize("path,identifier,device", [
    ("engineering.md", "team_python_style", "Global"),
    ("web.md", "guide-ux-web-001", "web"),
    ("phone.md", "guide-ux-mob-001", "phone, tablet"),
])
def test_ensure_guideline_metadata_and_rule_codes_render(guideline_sources, path, identifier, device):
    """Given real guidelines, When rendered, Then rule anchors and Core device metadata agree."""
    # Arrange
    root = guideline_sources
    # Act
    page = render(root, path)
    index, duplicates = build_index(str(root))
    # Assert
    assert not duplicates
    entry = index[("rc", f"{identifier.upper()}/R001")]
    rule = page.by_id(entry.anchor)
    assert rule.text == "R001"
    assert rule.attrs["aria-label"] == "Rule Code R001"
    assert rule.attrs["title"] == "Rule Code R001"
    metadata = next(node for node in page.root.elements() if node.has_class("m16t-document-metadata"))
    assert identifier in metadata.text
    assert "TYPEguide-" in metadata.text
    assert f"DEVICE{device}" in metadata.text
    assert not any(node.attrs.get("id", "").endswith("--R999") for node in page.root.elements())


def test_ensure_rule_references_resolve_to_document_qualified_anchors(guideline_sources):
    """Given local and cross-page references, When rendered, Then links target the right page-local rules."""
    # Arrange
    root = guideline_sources
    path = root / "web.md"
    path.write_text(path.read_text() + "\nFollow :rr:R001 and :rr:team_python_style/R004.\n")
    # Act
    page = render(root, "web.md")
    # Assert
    links = [node for node in page.root.elements("a") if node.has_class("ref-ref")]
    assert len(links) == 2
    assert any("GUIDE-UX-WEB-001--R001" in node.attrs["href"] for node in links)
    assert any("engineering" in node.attrs["href"] and "TEAM_PYTHON_STYLE--R004" in node.attrs["href"] for node in links)


def test_ensure_live_edits_refresh_rule_index_without_restarting(guideline_sources):
    """Given a cached rendering index, When a rule changes on disk, Then the next render uses the new code."""
    # Arrange
    root = guideline_sources
    render(root, "web.md")
    path = root / "web.md"
    path.write_text(path.read_text().replace(":rc:R001", ":rc:R002"))
    # Act
    page = render(root, "web.md")
    # Assert
    assert page.by_id("rc--GUIDE-UX-WEB-001--R002").text == "R002"
    assert not any(node.attrs.get("id") == "rc--GUIDE-UX-WEB-001--R001" for node in page.root.elements())


def test_ensure_rule_examples_and_wrong_document_types_do_not_create_anchors(guideline_sources):
    """Given examples and a PRD using a rule code, When parsed, Then only guideline rules become declarations."""
    # Arrange
    root = guideline_sources
    source = (root / "web.md").read_text().replace("type: guide-design", "type: prd")
    source += "\n`:rc:R002`\n\n> :rc:R003\n"
    # Act
    document = native.parse_document("prd.md", source)
    # Assert
    assert document["declarations"] == []
    assert any(item["code"] == "invalid-marker" for item in document["diagnostics"])


@pytest.mark.parametrize("scheme", ["default", "slate"])
def test_ensure_real_zensical_site_renders_guidelines_and_search_tags(tmp_path, scheme):
    """Given both guideline types and UX search tags, When Zensical builds, Then real HTML and search output contain them."""
    # Arrange
    docs = tmp_path / "docs"
    docs.mkdir()
    for path in FIXTURES.glob("*.md"):
        shutil.copyfile(path, docs / path.name)
    (docs / "index.md").write_text("# Guidelines\n\n[Web](web.md)\n\n[Engineering](engineering.md)\n")
    (tmp_path / "zensical.toml").write_text(
        '[project]\nsite_name = "Guidelines"\n'
        f'[project.theme.palette]\nscheme = "{scheme}"\n'
        '[project.markdown_extensions.pymdownx.superfences]\n'
        '[project.markdown_extensions.zensical_m16t]\nstrict = true\n'
    )
    # Act
    result = subprocess.run(
        [sys.executable, "-m", "zensical", "build", "--clean", "--strict"],
        cwd=tmp_path, capture_output=True, text=True, timeout=120,
    )
    # Assert
    assert result.returncode == 0, result.stdout + result.stderr
    page = Document((tmp_path / "site/web/index.html").read_text())
    assert page.by_id("rc--GUIDE-UX-WEB-001--R001").text == "R001"
    assert any(node.has_class("m16t-document-metadata") and "guide-design" in node.text for node in page.root.elements())
    search_path = tmp_path / "site/search.json"
    if not search_path.exists():
        search_path = tmp_path / "site/search/search_index.json"
    search = json.loads(search_path.read_text())
    entries = search.get("items", search.get("docs", []))
    assert any("UX" in entry.get("tags", []) for entry in entries if "web/" in entry.get("location", ""))
    assert not any(node.attrs.get("id", "").endswith("--R999") for node in page.root.elements())
    assert (docs / "web.md").read_text() == (FIXTURES / "web.md").read_text()


@pytest.mark.parametrize("invalid", ["device: []", "device: null", "device: [mobile]", "device: [web, web]"])
def test_ensure_strict_guideline_errors_fail_without_any_consumer(guideline_sources, invalid):
    """Given invalid guideline metadata, When any page renders strictly, Then native errors fail the build."""
    # Arrange
    root = guideline_sources
    path = root / "web.md"
    path.write_text(path.read_text().replace("device:\n  - web", invalid))
    # Act / Assert
    with pytest.raises(ValueError, match="device"):
        render(root, "engineering.md")


def test_ensure_nonstrict_invalid_guidelines_do_not_supply_rule_anchors(guideline_sources, caplog):
    """Given invalid metadata in non-strict mode, When rendered, Then rules stay literal and errors are reported."""
    # Arrange
    root = guideline_sources
    path = root / "web.md"
    source = path.read_text().replace("device:\n  - web", "device: []")
    path.write_text(source)
    parser = markdown.Markdown(extensions=["zensical_m16t"], extension_configs={
        "zensical_m16t": {"docs_dir": str(root), "page_src_override": "web.md", "strict": False},
    })
    # Act
    page = Document(parser.convert(source))
    # Assert
    assert not any(node.attrs.get("id") == "rc--GUIDE-UX-WEB-001--R001" for node in page.root.elements())
    assert "device" in caplog.text
    metadata = next(node for node in page.root.elements() if node.has_class("m16t-document-metadata"))
    assert "DEVICEInvalid" in metadata.text
    assert "DEVICEGlobal" not in metadata.text


def test_ensure_guideline_decisions_keep_decision_labels(guideline_sources):
    """Given a decision recorded alongside guideline rules, When rendered, Then it is not mislabeled as a Rule Code."""
    # Arrange
    root = guideline_sources
    path = root / "web.md"
    path.write_text(path.read_text() + "\n## :dc:D1 Decision\n\nKeep existing behavior.\n")
    # Act
    page = render(root, "web.md")
    # Assert
    decision = page.by_id("dc--GUIDE-UX-WEB-001--D1")
    assert decision.text == "D1"
    assert "Rule Code" not in decision.attrs.get("aria-label", "")
