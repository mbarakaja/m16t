from __future__ import annotations

import subprocess
import sys
from dataclasses import dataclass, field
from html.parser import HTMLParser
from urllib.parse import urlsplit

import pytest
from zensical_m16t.runtime import _STATES


@dataclass
class Node:
    tag: str
    attrs: dict = field(default_factory=dict)
    children: list = field(default_factory=list)

    @property
    def text(self):
        return "".join(child.text if isinstance(child, Node) else child for child in self.children)

    def elements(self, tag=None):
        for child in self.children:
            if isinstance(child, Node):
                if tag is None or child.tag == tag:
                    yield child
                yield from child.elements(tag)

    def has_class(self, name):
        return name in (self.attrs.get("class") or "").split()


class Document(HTMLParser):
    VOID = {"area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source", "track", "wbr"}

    def __init__(self, text):
        super().__init__()
        self.root = Node("document")
        self.stack = [self.root]
        self.feed(text)
        self.close()

    def handle_starttag(self, tag, attrs):
        node = Node(tag, dict(attrs))
        self.stack[-1].children.append(node)
        if tag not in self.VOID:
            self.stack.append(node)

    def handle_startendtag(self, tag, attrs):
        self.stack[-1].children.append(Node(tag, dict(attrs)))

    def handle_endtag(self, tag):
        for index in range(len(self.stack) - 1, 0, -1):
            if self.stack[index].tag == tag:
                del self.stack[index:]
                break

    def handle_data(self, data):
        self.stack[-1].children.append(data)

    def by_id(self, identifier):
        return next(node for node in self.root.elements() if node.attrs.get("id") == identifier)


def frontmatter(kind, identifier):
    return (
        f"---\nid: {identifier}\ntype: {kind}\ntitle: Rendering fixture\n"
        "version: 1.0.0\nowner: engineering\nupdated_at: 2026-10-18T00:00:00\n"
        "status: draft\n---\n"
    )


@pytest.fixture
def site_source(tmp_path):
    docs = tmp_path / "docs"
    (docs / "adr").mkdir(parents=True)
    sources = {
        "index.md": frontmatter("prd", "SITE-PRD-001") + (
            "# Rendering fixture\n\n## :rcs:7.1 - Foundation\n\n"
            "| :rt:Code | Requirement | Reasoning |\n|---|---|---|\n"
            "| REQ-7.1-001 | Export orders | Portability |\n\n"
            "### :rcs:3.1 The Title\n\n"
            "Satisfies :rr:SITE-PRD-001/REQ-7.1-001 and follows :dr:SITE-ADR-001/D1.\n\n"
            '!!! note "Traceability"\n'
            "    Satisfies :rr:SITE-PRD-001/REQ-7.1-001.\n\n"
            "???+ tip\n"
            "    Follows :dr:SITE-ADR-001/D1.\n\n"
            "### :rcs:3.1 The Title\n\n"
            "### :rcs:3.2 Explicit title {#authored-section}\n\n"
            "Protected `:dt:Code` and [:rcs:9.9 Linked example](https://example.com).\n\n"
            "```markdown\n### :rcs:9.9 Example only\n| :rt:Code | Requirement |\n```\n"
        ),
        "adr/decision.md": frontmatter("adr", "SITE-ADR-001") + (
            "# Export decision\n\n| :dt:Code | Decision |\n|---|---|\n| D1 | Use exports |\n"
        ),
    }
    for path, text in sources.items():
        (docs / path).write_text(text, encoding="utf-8")

    def configure(scheme):
        config = tmp_path / "zensical.toml"
        config.write_text(
            '[project]\nsite_name = "Marker rendering fixture"\n'
            'nav = ["index.md", "adr/decision.md"]\n\n'
            '[project.theme]\nfeatures = ["toc.follow"]\n\n'
            f'[project.theme.palette]\nscheme = "{scheme}"\nprimary = "indigo"\naccent = "teal"\n\n'
            '[project.markdown_extensions.tables]\n'
            '[project.markdown_extensions.admonition]\n'
            '[project.markdown_extensions.pymdownx.details]\n'
            '[project.markdown_extensions.attr_list]\n'
            '[project.markdown_extensions.fenced_code]\n'
            '[project.markdown_extensions.toc]\npermalink = true\n'
            '[project.markdown_extensions.zensical_m16t]\nstrict = true\n',
            encoding="utf-8",
        )
        return config

    return tmp_path, docs, sources, configure


@pytest.mark.parametrize("scheme", ["default", "slate"], ids=["light", "dark"])
def test_ensure_real_site_preserves_targets_and_renders_marker_presentation(site_source, scheme):
    """
    Given an extension-enabled site under either genuine theme,
    When Zensical builds without a page-source override,
    Then headings, navigation, badges, anchors, examples and source remain consistent.
    """
    # Arrange
    root, docs, sources, configure = site_source
    config = configure(scheme)

    # Act
    result = subprocess.run(
        [sys.executable, "-m", "zensical", "build", "--clean", "--strict", "-f", str(config)],
        cwd=root, capture_output=True, text=True, timeout=120,
    )

    # Assert
    assert result.returncode == 0, result.stdout + result.stderr
    home = Document((root / "site/index.html").read_text(encoding="utf-8"))
    decision = Document((root / "site/adr/decision/index.html").read_text(encoding="utf-8"))
    assert next(home.root.elements("body")).attrs["data-md-color-scheme"] == scheme
    expected = [
        ("rcs-71-foundation", "7.1 - Foundation", "7.1"),
        ("rcs-31-the-title", "3.1 The Title", "3.1"),
        ("rcs-31-the-title_1", "3.1 The Title", "3.1"),
        ("authored-section", "3.2 Explicit title", "3.2"),
    ]
    navigation = [node for node in home.root.elements("a") if node.has_class("md-nav__link")]
    for identifier, label, prefix in expected:
        heading = home.by_id(identifier)
        code = next(heading.elements("code"))
        assert code.text == prefix and code.has_class("ref-code--rcs")
        assert label in " ".join(heading.text.split()) and ":rcs:" not in heading.text
        permalink = next(node for node in heading.elements("a") if node.has_class("headerlink"))
        assert permalink.attrs["href"] == f"#{identifier}"
        links = [node for node in navigation if urlsplit(node.attrs.get("href") or "").fragment == identifier]
        assert any(" ".join(node.text.split()) == label for node in links)
        assert any(code.text == prefix for node in links for code in node.elements("code"))
    for document, kind, letter in [(home, "rt", "R"), (decision, "dt", "D")]:
        badge = next(node for node in document.root.elements("code") if node.has_class(f"ref-code--{kind}"))
        assert badge.text == letter
    assert any(node.has_class("m16t-document-metadata") and "SITE-PRD-001" in node.text for node in home.root.elements())
    references = [node for node in home.root.elements("a") if node.has_class("ref-ref")]
    assert len(references) == 4
    containers = [node for node in home.root.elements() if node.has_class("admonition") or node.tag == "details"]
    assert len(containers) == 2
    for container in containers:
        assert any(node.has_class("ref-ref") for node in container.elements("a"))
    for link in references:
        target = urlsplit(link.attrs["href"])
        target_file = root / "site" / target.path
        if target_file.is_dir():
            target_file /= "index.html"
        target_document = Document(target_file.read_text(encoding="utf-8"))
        assert target_document.by_id(target.fragment).tag == "code"
    assert any("### :rcs:9.9 Example only" in node.text for node in home.root.elements("pre"))
    assert any(node.text == ":dt:Code" for node in home.root.elements("code"))
    for path, text in sources.items():
        assert (docs / path).read_text(encoding="utf-8") == text


def test_ensure_real_host_context_supplies_source_for_rendering(site_source, monkeypatch):
    """
    Given real Zensical configuration without a page-source override,
    When the host establishes the current page and renders Markdown,
    Then metadata, declaration targets, typed links and TOC labels use that page.
    """
    # Arrange
    import zensical.config as host_config
    from zensical.markdown.render import render

    _, _, sources, configure = site_source
    monkeypatch.setattr(host_config, "_CONFIG", None)
    _STATES.clear()
    host_config.parse_config(str(configure("default")))

    # Act
    try:
        output = render(sources["index.md"], "index.md", "")
        document = Document(output["content"])
    finally:
        _STATES.clear()

    # Assert
    assert document.by_id("rcs-31-the-title").tag == "h3"
    assert document.by_id("rc--SITE-PRD-001--REQ-7.1-001").text == "REQ-7.1-001"
    assert any(node.has_class("m16t-document-metadata") for node in document.root.elements())
    fragments = {urlsplit(node.attrs["href"]).fragment for node in document.root.elements("a") if node.has_class("ref-ref")}
    assert fragments == {"rc--SITE-PRD-001--REQ-7.1-001", "dc--SITE-ADR-001--D1"}

    def flatten(items):
        for item in items:
            yield item
            yield from flatten(item["children"])

    entry = next(item for item in flatten(output["toc"]) if item["id"] == "rcs-31-the-title")
    assert entry["url"] == "#rcs-31-the-title"
    assert entry["title"] == "3.1 The Title"
    assert '<code class="ref-code ref-code--rcs">3.1</code>' in entry["content"]


def test_ensure_standalone_render_does_not_reuse_last_host_metadata(site_source, monkeypatch):
    """
    Given a host page has already rendered with specification metadata,
    When a separate Markdown instance renders without a host page context,
    Then the standalone output does not inherit that page's metadata.
    """
    # Arrange
    import markdown
    import zensical.config as host_config
    from zensical.markdown.render import render

    _, docs, sources, configure = site_source
    monkeypatch.setattr(host_config, "_CONFIG", None)
    _STATES.clear()
    host_config.parse_config(str(configure("default")))
    hosted = render(sources["index.md"], "index.md", "")
    standalone = markdown.Markdown(
        extensions=["zensical_m16t"],
        extension_configs={"zensical_m16t": {"docs_dir": str(docs)}},
    )

    # Act
    try:
        output = Document(standalone.convert("# Standalone page"))
    finally:
        _STATES.clear()

    # Assert
    assert any(node.has_class("m16t-document-metadata") for node in Document(hosted["content"]).root.elements())
    assert not any(node.has_class("m16t-document-metadata") for node in output.root.elements())
