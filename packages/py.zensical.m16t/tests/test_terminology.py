"""Behavioral coverage for the native terminology boundary and presentation."""

from __future__ import annotations

import json
import os
import xml.etree.ElementTree as etree
from pathlib import Path
from types import SimpleNamespace

import markdown
import pytest

from zensical_m16t import native
from zensical_m16t.index import adapt_workspace_snapshot, build_index
from zensical_m16t.runtime import IndexState, _STATES
from zensical_m16t.urls import reference_href
from test_site import Document

_MEMBER = "example.tenant.member"
_TERM = f"## :td:{_MEMBER} Tenant **member**\n\nCANONICAL-ONLY-PROSE.\n"
_PRD = "---\nid: TERM-PRD-001\ntype: prd\nstatus: draft\n---\n"


def _write(root, path, text):
    target = root / path
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(text.encode("utf-8"))
    return target


def _markdown(root, page="consumer.md", *, strict=True, **options):
    config = {
        "docs_dir": str(root),
        "page_src_override": page,
        "strict": strict,
        "css": False,
        **options,
    }
    return markdown.Markdown(
        extensions=["tables", "fenced_code", "attr_list", "toc", "zensical_m16t"],
        extension_configs={
            "zensical_m16t": config,
            "toc": {"permalink": True},
        },
    )


def _tree(html):
    def convert(node):
        element = etree.Element(node.tag, node.attrs)
        previous = None
        for child in node.children:
            if isinstance(child, str):
                if previous is None:
                    element.text = (element.text or "") + child
                else:
                    previous.tail = (previous.tail or "") + child
            else:
                previous = convert(child)
                element.append(previous)
        return element

    return convert(Document(html).root)


def _slice(text, range_):
    lines = text.split("\n")
    start, end = range_["start"], range_["end"]
    if start["line"] == end["line"]:
        return lines[start["line"]].encode("utf-8")[
            start["character"]:end["character"]
        ].decode("utf-8")
    pieces = [
        lines[start["line"]].encode("utf-8")[start["character"]:].decode("utf-8")
    ]
    pieces.extend(lines[start["line"] + 1:end["line"]])
    pieces.append(
        lines[end["line"]].encode("utf-8")[:end["character"]].decode("utf-8")
    )
    return "\n".join(pieces)


@pytest.fixture(autouse=True)
def isolated_index_cache():
    _STATES.clear()
    yield
    _STATES.clear()


def test_native_binding_matches_shared_terminology_fixture():
    """
    Given the same semantic fixture consumed by Core and CLI,
    When the native document-input workspace API indexes it,
    Then labels, definitions, references, and exact source tokens agree.
    """
    # Arrange
    fixture_path = (
        Path(__file__).resolve().parents[3]
        / "fixtures/m16t/terminology.json"
    )
    fixture = json.loads(fixture_path.read_text(encoding="utf-8"))
    sources = {item["path"]: item["text"] for item in fixture["documents"]}

    # Act
    result = native.build_workspace_index_from_documents(fixture["documents"])

    # Assert
    assert sorted(term["id"] for term in result["term_declarations"]) == sorted(
        fixture["expected_term_ids"]
    )
    member = next(term for term in result["term_declarations"] if term["id"] == _MEMBER)
    assert member["kind"] == "term"
    assert member["preferred_term"] == "Tenant member"
    assert member["heading_markdown"] == "Tenant **member**"
    assert member["platform"] == "example" and member["domain"] == "tenant"
    assert "### Context" in member["definition"]
    assert ":td:example.tenant.membership" not in member["definition"]
    source = sources[member["source"]["path"]]
    assert _slice(source, member["id_range"]) == _MEMBER
    assert _slice(source, member["source"]["range"]) == f":td:{_MEMBER}"
    references = [
        reference
        for reference in result["term_references"]
        if reference["id"] == _MEMBER
    ]
    assert sorted(reference["source"]["path"] for reference in references) == (
        fixture["expected_member_reference_paths"]
    )
    assert all(reference["resolved"] for reference in references)
    for reference in references:
        text = sources[reference["source"]["path"]]
        assert _slice(text, reference["id_range"]) == _MEMBER
        assert _slice(text, reference["source"]["range"]) == f":tr:{_MEMBER}"
    assert all(
        not term["id"].startswith("example.fake")
        for term in result["term_declarations"]
    )


@pytest.mark.parametrize(
    "value",
    [
        "example.user.account",
        "example.tenant.tenant",
        "example.tenant.membership",
        "example.tenant.member",
        "example.tenant.owner",
        "example.tenant.scoped-data",
        "example.tenant.lifecycle-state",
    ],
)
def test_native_term_validator_accepts_documented_ids(value):
    assert native.is_valid_term_id(value)


@pytest.mark.parametrize(
    "value",
    [
        "Example.tenant.member",
        "example.tenant.Member",
        "example.tenant.member.extra",
        "example..member",
        "example.tenant.member_thing",
        "example/tenant/member",
        "example.tenant.123",
        "example.tenant.-member",
        "example.tenant.member-",
        "example.tenant.member--thing",
        " example.tenant.member",
        "example.tenant.member ",
    ],
)
def test_native_term_validator_does_not_normalize_invalid_ids(value):
    assert not native.is_valid_term_id(value)


@pytest.mark.parametrize("endpoint", ["parse", "documents", "filesystem"])
def test_old_native_bindings_are_rejected_explicitly(monkeypatch, endpoint):
    old = json.dumps({"declarations": [], "references": [], "documents": []})
    monkeypatch.setattr(
        native,
        "_module",
        lambda: SimpleNamespace(
            parse_document_json=lambda *_: old,
            build_workspace_index_from_documents=lambda *_: old,
            build_workspace_index=lambda *_: old,
        ),
    )
    with pytest.raises(RuntimeError, match="m16t-core with terminology support"):
        if endpoint == "parse":
            native.parse_document("page.md", "# Page")
        elif endpoint == "documents":
            native.build_workspace_index_from_documents([])
        else:
            native.build_workspace_index(".")


def test_local_parse_keeps_exact_unicode_crlf_ranges_and_unresolved_state():
    source = f"# Notes\r\n\r\nEmoji 😀 :tr:{_MEMBER}.\r\nWrapped\r\n:tr:{_MEMBER}"
    document = native.parse_document("notes.md", source)
    assert len(document["term_references"]) == 2
    for reference in document["term_references"]:
        assert not reference["resolved"]
        assert _slice(source, reference["source"]["range"]) == f":tr:{_MEMBER}"
        assert _slice(source, reference["id_range"]) == _MEMBER
    assert document["term_references"][0]["source"]["range"]["start"]["character"] == len(
        "Emoji 😀 ".encode("utf-8")
    )


def test_terms_render_as_human_headings_and_plain_links_in_all_containers(tmp_path):
    # Arrange
    _write(tmp_path, "concepts/tenant.md", _TERM)
    body = (
        f"# Working with :tr:{_MEMBER}\n\n"
        f"Paragraph :tr:{_MEMBER}.\n\n"
        f"- List :tr:{_MEMBER}!\n\n"
        "| Concept |\n|---|\n"
        f"| :tr:{_MEMBER} |\n"
    )
    _write(tmp_path, "consumer.md", _PRD + body)
    md = _markdown(tmp_path)

    # Act
    root = _tree(md.convert(body))

    # Assert
    links = root.findall(".//a[@class='m16t-term-reference']")
    assert len(links) == 4
    assert all(link.text == "Tenant member" for link in links)
    assert all(link.find("code") is None and not list(link) for link in links)
    assert all(
        link.attrib["href"] == f"concepts/tenant.md#td--{_MEMBER}"
        for link in links
    )
    paragraph = root.find("p")
    assert "".join(paragraph.itertext()) == "Paragraph Tenant member."
    heading = root.find("h1")
    assert heading.attrib["id"] == "working-with-tenant-member"
    assert ":tr:" not in "".join(heading.itertext())
    assert md.toc_tokens[0]["name"] == "Working with Tenant member"
    assert md.toc_tokens[0]["id"] == "working-with-tenant-member"

    declaration_md = _markdown(tmp_path, "concepts/tenant.md")
    declaration = _tree(declaration_md.convert(_TERM)).find("h2")
    assert declaration.attrib["id"] == f"td--{_MEMBER}"
    assert declaration.find("strong").text == "member"
    assert declaration.find("span") is None
    assert ":td:" not in "".join(declaration.itertext())
    assert _MEMBER not in "".join(declaration.itertext())
    assert declaration.find("a").attrib["href"] == f"#td--{_MEMBER}"
    assert declaration_md.toc_tokens[0]["name"] == "Tenant member"


@pytest.mark.parametrize("level", range(1, 7))
def test_all_heading_levels_receive_the_exact_canonical_fragment(tmp_path, level):
    source = f"{'#' * level} :td:{_MEMBER} Tenant member\n\nDefinition.\n"
    _write(tmp_path, "concept.md", source)
    md = _markdown(tmp_path, "concept.md")
    heading = _tree(md.convert(source)).find(f"h{level}")
    assert heading.attrib["id"] == f"td--{_MEMBER}"
    assert md.toc_tokens[0]["id"] == f"td--{_MEMBER}"


def test_dot_and_hyphen_namespaces_keep_distinct_fragments(tmp_path):
    first = "example.tenant.member-profile"
    second = "example-tenant.member.profile"
    source = (
        f"## :td:{first} First\n\nDefinition.\n\n"
        f"## :td:{second} Second\n\nDefinition.\n"
    )
    _write(tmp_path, "concepts.md", source)
    root = _tree(_markdown(tmp_path, "concepts.md").convert(source))
    assert {heading.attrib["id"] for heading in root.findall("h2")} == {
        f"td--{first}",
        f"td--{second}",
    }


def test_same_page_reference_uses_the_existing_source_relative_adapter(tmp_path):
    source = _TERM + f"\n## Usage\n\nUse :tr:{_MEMBER}.\n"
    _write(tmp_path, "concepts.md", source)
    root = _tree(_markdown(tmp_path, "concepts.md").convert(source))
    link = root.find(".//a[@class='m16t-term-reference']")
    assert link.attrib["href"] == reference_href(
        "concepts.md", "concepts.md", f"td--{_MEMBER}"
    )


def test_protected_occurrences_remain_literal_without_nested_links(tmp_path):
    _write(tmp_path, "concepts.md", _TERM)
    source = (
        f"`:tr:{_MEMBER}`\n\n"
        f"[:tr:{_MEMBER}](https://example.test/)\n\n"
        f"> :tr:{_MEMBER}\n\n"
        f"    :tr:{_MEMBER}\n\n"
        f"<!-- :tr:{_MEMBER} -->\n\n"
        f"<span>:tr:{_MEMBER}</span>\n\n"
        "```markdown\n"
        f"## :td:{_MEMBER} Protected duplicate\n\n"
        f":tr:{_MEMBER}\n"
        "```\n\n"
        f"Live :tr:{_MEMBER}.\n"
    )
    _write(tmp_path, "consumer.md", source)
    root = _tree(_markdown(tmp_path).convert(source))
    references = root.findall(".//a[@class='m16t-term-reference']")
    assert len(references) == 1
    existing = root.find(".//a[@href='https://example.test/']")
    assert existing.text == f":tr:{_MEMBER}"
    assert not existing.findall(".//a")
    assert root.find("blockquote/p").text == f":tr:{_MEMBER}"
    assert f":td:{_MEMBER}" in "".join(root.find("pre").itertext()) or any(
        f":td:{_MEMBER}" in "".join(pre.itertext()) for pre in root.findall("pre")
    )


@pytest.mark.parametrize(
    "broken",
    [
        f"## :td:{_MEMBER} First\n\nDefinition.\n\n"
        f"## :td:{_MEMBER} Again\n\nDefinition.\n",
        "## :td:Example.tenant.member Member\n\nDefinition.\n",
        "## :td:example.tenant.member.extra Member\n\nDefinition.\n",
        f"Paragraph :td:{_MEMBER} Member.\n",
        f"## :td:{_MEMBER}\n\nDefinition.\n",
        f"## :td:{_MEMBER} Member\n",
        f"## :td:{_MEMBER} Member\n\n<!-- comment only -->\n",
        f"## :td:{_MEMBER} Member\n\nDefinition.\n\n"
        "### :td:example.tenant.owner Owner\n\nDefinition.\n",
        ":tr:example.tenant.missing\n",
        ":tr:example.tenant.member.extra\n",
        ":tr:TERM-PRD-001/REQ-001\n",
    ],
)
def test_strict_errors_surface_when_an_unrelated_page_renders(tmp_path, broken):
    _write(tmp_path, "broken.md", broken)
    _write(tmp_path, "consumer.md", "# Unrelated page\n")
    md = _markdown(tmp_path)
    with pytest.raises(ValueError, match="term"):
        md.convert("# Unrelated page\n")


def test_cross_file_and_inactive_duplicates_never_select_a_target(tmp_path, caplog):
    _write(tmp_path, "one.md", _TERM)
    _write(
        tmp_path,
        "old.md",
        "---\nid: OLD-PRD-001\ntype: prd\nstatus: superseded\n---\n" + _TERM,
    )
    source = f"Use :tr:{_MEMBER}.\n"
    _write(tmp_path, "consumer.md", source)
    html = _markdown(tmp_path, strict=False).convert(source)
    assert f":tr:{_MEMBER}" in html
    assert "m16t-term-reference" not in html
    assert "duplicate" in caplog.text
    assert _MEMBER in caplog.text


def test_terminal_canonical_source_is_not_active_vocabulary(tmp_path):
    _write(
        tmp_path,
        "old.md",
        "---\nid: OLD-PRD-001\ntype: prd\nstatus: rejected\n---\n" + _TERM,
    )
    source = f"Use :tr:{_MEMBER}.\n"
    _write(tmp_path, "consumer.md", source)
    with pytest.raises(ValueError, match=_MEMBER):
        _markdown(tmp_path).convert(source)


def test_non_strict_invalid_extended_reference_is_visible_not_prefix_linked(tmp_path):
    _write(tmp_path, "concepts.md", _TERM)
    source = f"Use :tr:{_MEMBER}.extra and :tr:example.tenant.missing.\n"
    _write(tmp_path, "consumer.md", source)
    html = _markdown(tmp_path, strict=False).convert(source)
    assert f":tr:{_MEMBER}.extra" in html
    assert ":tr:example.tenant.missing" in html
    assert "m16t-term-reference" not in html


@pytest.mark.parametrize("custom", ["authored-other-id", "td--example.tenant.member"])
def test_custom_heading_identity_must_match_the_canonical_target(tmp_path, custom):
    source = (f"## :td:{_MEMBER} Tenant member {{#{custom}}}\n\nDefinition.\n"
              f"\n## Usage\n\nUse :tr:{_MEMBER}.\n\n::: speckit-terminology\n")
    _write(tmp_path, "concepts.md", source)
    md = _markdown(tmp_path, "concepts.md")
    if custom != f"td--{_MEMBER}":
        with pytest.raises(ValueError, match="conflicting custom heading ID"):
            md.convert(source)
    else:
        root = _tree(md.convert(source))
        assert root.find("h2").attrib["id"] == custom
        assert root.find(".//a[@class='m16t-term-reference']").text == "Tenant member"
        assert root.find("table/tbody/tr/td/a").text == "Tenant member"
        assert md.toc_tokens[0]["name"] == "Tenant member"
        parsed = native.build_workspace_index_from_documents([{"path": "concepts.md", "text": source}])
        assert parsed["term_declarations"][0]["preferred_term"] == "Tenant member"


def test_directive_is_deterministic_accessible_and_renders_full_definitions(tmp_path):
    _write(
        tmp_path,
        "concepts/terms.md",
        "## :td:example.tenant.zebra Zebra\n\nCANONICAL-ONLY-PROSE.\n\n"
        "## :td:example.user.account Account\n\n"
        "OTHER **CANONICAL** PROSE referencing :tr:example.tenant.zebra and "
        "[details](guide.md#more).\n\n"
        "- First detail\n- Second detail\n",
    )
    source = "# Terminology\n\n::: speckit-terminology\n"
    _write(tmp_path, "terminology.md", source)
    root = _tree(_markdown(tmp_path, "terminology.md").convert(source))
    table = root.find("table")
    assert table.find("caption").text == "Terminology"
    assert all(cell.attrib["scope"] == "col" for cell in table.findall("./thead/tr/th"))
    assert [cell.text for cell in table.findall("./thead/tr/th")] == [
        "Term",
        "Definition",
    ]
    rows = table.findall("./tbody/tr")
    assert [row[0].find("a").text for row in rows] == ["Account", "Zebra"]
    assert rows[0][0].find("a").attrib["href"] == (
        "concepts/terms.md#td--example.user.account"
    )
    assert rows[0][1].find("p/strong").text == "CANONICAL"
    reference = rows[0][1].find("p/a")
    assert reference.text == "Zebra"
    assert reference.attrib["href"] == "concepts/terms.md#td--example.tenant.zebra"
    assert rows[0][1].findall("p/a")[1].attrib["href"] == "concepts/guide.md#more"
    assert [
        "".join(item.itertext()).strip()
        for item in rows[0][1].findall("ul/li")
    ] == [
        "First detail",
        "Second detail",
    ]
    assert "CANONICAL-ONLY-PROSE" in "".join(table.itertext())
    assert "OTHER CANONICAL PROSE" in "".join(table.itertext())
    assert (tmp_path / "terminology.md").read_text(encoding="utf-8") == source


def test_directive_empty_state_and_standalone_placement(tmp_path):
    source = (
        "# Terminology\n\n::: speckit-terminology\n\n"
        "Inline ::: speckit-terminology is not a directive.\n\n"
        "> ::: speckit-terminology\n\n"
        "```markdown\n::: speckit-terminology\n```\n"
    )
    _write(tmp_path, "terminology.md", source)
    root = _tree(_markdown(tmp_path, "terminology.md").convert(source))
    assert len(root.findall("./p[@class='m16t-terminology-empty']")) == 1
    assert "No terminology declarations are available." in "".join(root.itertext())
    assert not root.findall("table")
    assert "Inline ::: speckit-terminology" in "".join(root.itertext())
    assert root.find("blockquote/p").text == "::: speckit-terminology"
    assert root.find("pre/code").text.strip() == "::: speckit-terminology"


@pytest.mark.parametrize("kind", ["missing", "outside", "unsupported-suffix"])
def test_snapshot_adapter_rejects_non_renderable_canonical_sources(tmp_path, kind):
    docs = tmp_path / "docs"
    docs.mkdir()
    src = "term.MD" if kind == "unsupported-suffix" else "term.md"
    snapshot = native.build_workspace_index_from_documents(
        [{"path": src, "text": _TERM}]
    )
    if kind == "outside":
        outside = _write(tmp_path, "outside.md", _TERM)
        (docs / src).symlink_to(outside)
    elif kind == "unsupported-suffix":
        _write(docs, src, _TERM)

    index, _ = adapt_workspace_snapshot(str(docs), snapshot)
    assert ("td", _MEMBER) not in index
    assert any("non-renderable" in error for error in index.term_errors)


def test_strict_rejects_a_core_resolved_but_unrewritable_source(tmp_path):
    _write(tmp_path, "concept.MD", _TERM)
    _write(tmp_path, "consumer.md", "# Unrelated\n")
    with pytest.raises(ValueError, match="non-renderable"):
        _markdown(tmp_path).convert("# Unrelated\n")


def test_strictness_change_does_not_reuse_a_non_strict_rendering_policy(tmp_path):
    source = ":tr:example.tenant.missing\n"
    _write(tmp_path, "consumer.md", source)
    assert ":tr:example.tenant.missing" in _markdown(tmp_path, strict=False).convert(source)
    with pytest.raises(ValueError, match="missing"):
        _markdown(tmp_path, strict=True).convert(source)


def test_type_setting_change_updates_rendered_code_anchors(tmp_path):
    body = ":rc:REQ-001\n\n:dc:D1\n"
    _write(tmp_path, "consumer.md", _PRD + body)
    requirements = _tree(_markdown(tmp_path, types=["rc"]).convert(body))
    decisions = _tree(_markdown(tmp_path, types=["dc"]).convert(body))
    assert requirements.find(".//code[@id='rc--TERM-PRD-001--REQ-001']") is not None
    assert requirements.find(".//code[@id='dc--TERM-PRD-001--D1']") is None
    assert decisions.find(".//code[@id='dc--TERM-PRD-001--D1']") is not None
    assert decisions.find(".//code[@id='rc--TERM-PRD-001--REQ-001']") is None


def test_cached_term_failures_remain_fatal_and_recover_after_source_change(tmp_path):
    broken = _write(tmp_path, "consumer.md", ":tr:example.tenant.missing\n")
    state = IndexState(str(tmp_path), ("rc", "dc"), True)
    for _ in range(2):
        with pytest.raises(ValueError, match="missing"):
            state.resolve()
    broken.write_text("# Fixed\n", encoding="utf-8")
    stat = broken.stat()
    os.utime(broken, ns=(stat.st_atime_ns, stat.st_mtime_ns + 1_000_000))
    assert state.resolve().snapshot["term_references"] == []


def test_cache_tracks_preferred_labels_moves_and_configuration_changes(tmp_path):
    docs = tmp_path / "docs"
    docs.mkdir()
    source = _write(docs, "concepts.md", _TERM)
    config = _write(
        tmp_path,
        "m16t.toml",
        '[workspace]\nincludes = ["."]\nexcludes = []\n',
    )
    state = IndexState(str(docs), ("rc", "dc"), False, str(tmp_path))
    assert state.resolve()[("td", _MEMBER)].preferred_term == "Tenant member"

    source.write_text(_TERM.replace("Tenant **member**", "Membership participant"), encoding="utf-8")
    stat = source.stat()
    os.utime(source, ns=(stat.st_atime_ns, stat.st_mtime_ns + 1_000_000))
    assert state.resolve()[("td", _MEMBER)].preferred_term == "Membership participant"

    moved = docs / "moved.md"
    source.rename(moved)
    assert state.resolve()[("td", _MEMBER)].src == "moved.md"

    config.write_text(
        '[workspace]\nincludes = ["."]\nexcludes = ["moved.md"]\n',
        encoding="utf-8",
    )
    stat = config.stat()
    os.utime(config, ns=(stat.st_atime_ns, stat.st_mtime_ns + 1_000_000))
    assert ("td", _MEMBER) not in state.resolve()


def test_existing_requirement_and_decision_fragments_are_unchanged(tmp_path):
    _write(
        tmp_path,
        "spec.md",
        _PRD + ":rc:REQ-001\n\n" + _TERM,
    )
    _write(
        tmp_path,
        "decision.md",
        "---\nid: TERM-ADR-001\ntype: adr\n---\n:dc:D1\n",
    )
    index, _ = build_index(str(tmp_path))
    assert index[("rc", "TERM-PRD-001/REQ-001")].anchor == (
        "rc--TERM-PRD-001--REQ-001"
    )
    assert index[("dc", "TERM-ADR-001/D1")].anchor == "dc--TERM-ADR-001--D1"
    assert index[("td", _MEMBER)].anchor == f"td--{_MEMBER}"


def test_strict_wrong_kind_requirement_reference_to_term_fails_globally(tmp_path):
    _write(tmp_path, "concepts.md", _TERM)
    _write(tmp_path, "invalid.md", _PRD + f"Use :rr:{_MEMBER}.\n")
    _write(tmp_path, "consumer.md", "# Unrelated\n")
    with pytest.raises(ValueError, match="wrong-kind-reference"):
        _markdown(tmp_path).convert("# Unrelated\n")


def test_repeated_frontmatter_content_does_not_steal_a_body_declaration(tmp_path):
    body = "# :td:a.b.c Member\n\nDefinition: prose."
    source = "---\n" + body + "\n\n\n---\n" + body
    _write(tmp_path, "concept.md", source)
    consumer = "Use :tr:a.b.c.\n"
    _write(tmp_path, "consumer.md", consumer)
    declaration = _tree(_markdown(tmp_path, "concept.md").convert(body))
    reference = _tree(_markdown(tmp_path).convert(consumer))
    assert declaration.find("h1").attrib["id"] == "td--a.b.c"
    assert declaration.find("h1").text == "Member"
    assert reference.find(".//a[@class='m16t-term-reference']").attrib["href"] == "concept.md#td--a.b.c"


def test_multiline_setext_terms_and_reference_headings_render_real_targets(tmp_path):
    source = (" :td:a.b.c Tenant\nmember\n-----\n\nDefinition.\n\n"
              "Working with :tr:a.b.c\nand another line\n=====================\n")
    _write(tmp_path, "concept.md", source)
    md = _markdown(tmp_path, "concept.md")
    root = _tree(md.convert(source))
    heading = root.find("h2")
    assert heading.attrib["id"] == "td--a.b.c"
    assert heading.text == "Tenant member"
    reference_heading = root.find("h1")
    assert reference_heading.attrib["id"] == "working-with-tenant-member-and-another-line"
    assert reference_heading.find("a").attrib["href"] == "#td--a.b.c"
    assert not root.findall("hr")
    assert ":td:" not in "".join(root.itertext()) and ":tr:" not in "".join(root.itertext())


def test_strict_rendering_rejects_a_canonical_heading_removed_by_a_host_transform(tmp_path):
    from markdown.treeprocessors import Treeprocessor

    class RemoveHeading(Treeprocessor):
        def run(self, root):
            for heading in root.iter("h2"):
                heading.tag = "p"

    _write(tmp_path, "concept.md", _TERM)
    md = _markdown(tmp_path, "concept.md")
    md.treeprocessors.register(RemoveHeading(md), "test_remove_heading", 9)
    with pytest.raises(ValueError, match="non-renderable canonical heading"):
        md.convert(_TERM)


def test_undefined_bracketed_link_syntax_keeps_live_references(tmp_path):
    _write(tmp_path, "concept.md", "## :td:a.b.c Member\n\nDefinition.\n")
    body = "See [:tr:a.b.c].\n\nSee [:tr:a.b.c][].\n\nSee [:tr:a.b.c][missing].\n"
    _write(tmp_path, "consumer.md", body)
    root = _tree(_markdown(tmp_path).convert(body))
    links = root.findall(".//a[@class='m16t-term-reference']")
    assert len(links) == 3
    assert all(link.attrib["href"] == "concept.md#td--a.b.c" for link in links)
    assert all(link.text == "Member" for link in links)


def test_non_strict_custom_id_conflict_remains_unresolved_globally(tmp_path, caplog):
    _write(tmp_path, "concept.md", "## :td:a.b.c Member {#other}\n\nDefinition.\n")
    source = "Use :tr:a.b.c.\n\n::: speckit-terminology\n"
    _write(tmp_path, "consumer.md", source)
    html = _markdown(tmp_path, strict=False).convert(source)
    assert ":tr:a.b.c" in html
    assert "#td--a.b.c" not in html
    assert "conflicting custom heading ID" in caplog.text
