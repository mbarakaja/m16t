"""Clean host builds exercise real link rewriting, navigation, and indexing."""

from __future__ import annotations

import json
import subprocess
import sys
from urllib.parse import urljoin, urlsplit

import pytest

from test_site import Document, frontmatter

_MEMBER = "example.tenant.member"
_USER = "example.user.account"


@pytest.mark.parametrize("directory_urls", [True, False], ids=["directory", "flat"])
def test_real_site_term_targets_navigation_and_generated_index(tmp_path, directory_urls):
    """
    Given ordinary canonical pages, a PRD consumer, and an authored index page,
    When Zensical builds under a non-root deployment base,
    Then generated links reach real headings and search/TOC labels are readable.
    """
    # Arrange
    docs = tmp_path / "docs"
    (docs / "concepts").mkdir(parents=True)
    (docs / "guides").mkdir()
    sources = {
        "index.md": "# Home\n\n[Consumer](guides/consumer.md)\n\n[Terminology](terminology.md)\n",
        "concepts/tenant.md": (
            "# Tenant concepts\n\n"
            f"## :td:{_MEMBER} Tenant **member**\n\n"
            "CANONICAL-ONLY-MEMBER-DEFINITION.\n\n"
            f"## :td:{_USER} User\n\n"
            "CANONICAL-ONLY-USER-DEFINITION.\n"
        ),
        "guides/consumer.md": frontmatter("prd", "TERM-PRD-001") + (
            f"# Working with :tr:{_MEMBER}\n\n"
            f"Paragraph :tr:{_MEMBER}.\n\n"
            f"- List :tr:{_USER}.\n\n"
            "| Concept |\n|---|\n"
            f"| :tr:{_MEMBER} |\n\n"
            "## Requirements\n\n"
            "| :rt:Code | Requirement |\n|---|---|\n"
            "| REQ-001 | Export members |\n\n"
            "Uses :rr:TERM-PRD-001/REQ-001.\n"
        ),
        "terminology.md": "# Terminology\n\n::: speckit-terminology\n",
    }
    for path, text in sources.items():
        (docs / path).write_text(text, encoding="utf-8")
    config = tmp_path / "zensical.toml"
    config.write_text(
        '[project]\n'
        'site_name = "Terminology fixture"\n'
        'site_url = "https://example.test/handbook/"\n'
        f'use_directory_urls = {str(directory_urls).lower()}\n'
        'nav = ["index.md", "guides/consumer.md", "concepts/tenant.md", "terminology.md"]\n\n'
        '[project.markdown_extensions.tables]\n'
        '[project.markdown_extensions.attr_list]\n'
        '[project.markdown_extensions.fenced_code]\n'
        '[project.markdown_extensions.toc]\n'
        'permalink = true\n'
        '[project.markdown_extensions.zensical_m16t]\n'
        'strict = true\n',
        encoding="utf-8",
    )

    # Act
    result = subprocess.run(
        [
            sys.executable,
            "-m",
            "zensical",
            "build",
            "--clean",
            "--strict",
            "-f",
            str(config),
        ],
        cwd=tmp_path,
        capture_output=True,
        text=True,
        timeout=120,
    )

    # Assert
    assert result.returncode == 0, result.stdout + result.stderr
    site = tmp_path / "site"

    def output_path(source):
        stem = source.removesuffix(".md")
        return f"{stem}/index.html" if directory_urls else f"{stem}.html"

    paths = {
        source: output_path(source)
        for source in ("concepts/tenant.md", "guides/consumer.md", "terminology.md")
    }
    rendered = {
        source: Document((site / path).read_text(encoding="utf-8"))
        for source, path in paths.items()
    }
    canonical = rendered["concepts/tenant.md"]
    for identity, label in [(_MEMBER, "Tenant member"), (_USER, "User")]:
        heading = canonical.by_id(f"td--{identity}")
        assert heading.tag == "h2"
        assert label in " ".join(heading.text.split())
        assert ":td:" not in heading.text
        permalink = next(
            link for link in heading.elements("a") if link.has_class("headerlink")
        )
        assert permalink.attrs["href"] == f"#td--{identity}"

    def assert_target(source, link):
        relative_page = paths[source]
        if directory_urls:
            relative_page = relative_page.removesuffix("index.html")
        absolute = urljoin(
            f"https://example.test/handbook/{relative_page}",
            link.attrs["href"],
        )
        target = urlsplit(absolute)
        assert target.netloc == "example.test"
        assert target.path.startswith("/handbook/")
        relative = target.path.removeprefix("/handbook/")
        target_file = site / relative
        if target.path.endswith("/"):
            target_file /= "index.html"
        destination = Document(target_file.read_text(encoding="utf-8"))
        assert destination.by_id(target.fragment).tag in {"h2", "code"}

    consumer = rendered["guides/consumer.md"]
    references = [
        link
        for link in consumer.root.elements("a")
        if link.has_class("m16t-term-reference")
    ]
    assert len(references) == 4
    for link in references:
        assert not list(link.elements("code"))
        assert link.text in {"Tenant member", "User"}
        assert_target("guides/consumer.md", link)

    for source, document in rendered.items():
        navigation = [
            link
            for link in document.root.elements("a")
            if link.has_class("md-nav__link")
        ]
        assert all(":td:" not in link.text and ":tr:" not in link.text for link in navigation)

    consumer_title = consumer.by_id("working-with-tenant-member")
    assert "Working with Tenant member" in " ".join(consumer_title.text.split())

    terminology = rendered["terminology.md"]
    table = next(
        table
        for table in terminology.root.elements("table")
        if any(caption.text == "Terminology" for caption in table.elements("caption"))
    )
    assert "CANONICAL-ONLY-MEMBER-DEFINITION" in table.text
    assert "CANONICAL-ONLY-USER-DEFINITION" in table.text
    term_links = list(table.elements("a"))
    assert [link.text for link in term_links] == ["Tenant member", "User"]
    for link in term_links:
        assert_target("terminology.md", link)

    requirement_links = [
        link for link in consumer.root.elements("a") if link.has_class("ref-ref--rc")
    ]
    assert requirement_links, (
        "Expected ref-ref--rc link in consumer.md; paragraphs: "
        + repr([p.text for p in consumer.root.elements("p")])
    )
    requirement = requirement_links[0]
    assert_target("guides/consumer.md", requirement)

    search_file = next(
        path
        for path in (site / "search.json", site / "search/search_index.json")
        if path.is_file()
    )
    search = json.loads(search_file.read_text(encoding="utf-8"))
    items = search["items"] if "items" in search else search["docs"]
    index_items = [
        item for item in items if urlsplit(item["location"]).path.startswith("terminology")
    ]
    assert index_items
    index_text = " ".join(item.get("text", "") for item in index_items)
    assert "Tenant member" in index_text and "User" in index_text
    assert "CANONICAL-ONLY-MEMBER-DEFINITION" in index_text
    assert "CANONICAL-ONLY-USER-DEFINITION" in index_text
    assert all(
        ":td:" not in item.get("title", "") and ":tr:" not in item.get("title", "")
        for item in items
    )

    for path, text in sources.items():
        assert (docs / path).read_text(encoding="utf-8") == text



def test_later_term_headings_do_not_replace_the_real_page_title(tmp_path):
    docs = tmp_path / "docs"
    docs.mkdir()
    sources = {
        "index.md": "# Home\n",
        "concept.md": "# :td:a.b.c Member\n\nDefinition.\n",
        "declaration.md": "# Overview\n\n# :td:a.b.d Owner\n\nDefinition.\n",
        "reference.md": "# Guide\n\n# Working with :tr:a.b.c\n",
    }
    for path, source in sources.items():
        (docs / path).write_text(source, encoding="utf-8")
    config = tmp_path / "zensical.toml"
    config.write_text(
        '[project]\nsite_name = "Page title ownership"\n'
        'nav = ["index.md", "concept.md", "declaration.md", "reference.md"]\n'
        '[project.markdown_extensions.toc]\npermalink = true\n'
        '[project.markdown_extensions.zensical_m16t]\nstrict = true\n',
        encoding="utf-8",
    )
    result = subprocess.run([sys.executable, "-m", "zensical", "build", "--clean", "--strict", "-f", str(config)],
                            cwd=tmp_path, capture_output=True, text=True, timeout=120)
    assert result.returncode == 0, result.stdout + result.stderr
    home = Document((tmp_path / "site/index.html").read_text(encoding="utf-8"))
    navigation = [link for link in home.root.elements("a") if link.has_class("md-nav__link")]
    labels = {urlsplit(urljoin("https://example.test/", link.attrs.get("href", ""))).path.lstrip("/"): " ".join(link.text.split()) for link in navigation}
    assert labels["concept/"] == "Member"
    assert labels["declaration/"] == "Overview"
    assert labels["reference/"] == "Guide"
