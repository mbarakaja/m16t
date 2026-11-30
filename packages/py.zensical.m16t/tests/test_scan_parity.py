"""Render-parity guard for the definition scanner (PR #263 blocking issue #1).

A ``:rc:``/``:dc:`` sigil is a definition **iff** the renderer emits its anchor.
This feeds the same fixtures through both the indexer (``build_index``) and the
real Markdown pipeline configured like production, and asserts that whether the
indexer registers a definition matches whether the renderer emits its anchor —
for every context. It is the drift guard between parsed Markdown liveness, the
spec-index source rules, and the production ``pymdownx`` stack.
"""

from __future__ import annotations

import markdown
import pytest
from zensical_m16t.index import build_index
from zensical_m16t.runtime import _STATES

# The protected-region-relevant subset of the production markdown_extensions
# (see zensical.toml [project.markdown_extensions.*]): fenced/tilde code via
# superfences, inline code via inlinehilite/core, HTML comments via md_in_html,
# tables for cell definitions, plus the extension under test.
_PROD_EXTS = [
    "tables",
    "def_list",
    "md_in_html",
    "pymdownx.arithmatex",
    "pymdownx.superfences",
    "pymdownx.tilde",
    "pymdownx.highlight",
    "pymdownx.inlinehilite",
    "zensical_m16t",
]

# (id, source, code) — the code that appears once in `source`. `anchored` is
# discovered from the real renderer, so the test asserts parity, not a hardcoded
# expectation that could itself drift.
CONTEXTS = [
    ("prose", "A requirement :rc:RC-01 in ordinary prose.", "RC-01"),
    ("table_cell", "| :rc:RC-02 | owns it |\n|--|--|\n| a | b |", "RC-02"),
    ("fenced_backtick", "```markdown\n:rc:RC-03\n```", "RC-03"),
    ("fenced_tilde", "~~~\n:rc:RC-04\n~~~", "RC-04"),
    ("fenced_indented_opener", "  ```\n  :rc:RC-05\n  ```", "RC-05"),
    ("inline_span", "Write the sigil `:rc:RC-06` in the cell.", "RC-06"),
    ("comment_single_line", "<!-- reserve :rc:RC-07 for later -->\nprose", "RC-07"),
    ("comment_multi_line", "<!--\nreserve :rc:RC-08\nfor later\n-->\nprose", "RC-08"),
    ("indented_code", "prose\n\n    :rc:RC-09\n", "RC-09"),
    ("mixed_def_and_span", "Real def :rc:RC-10 and unrelated `code` here.", "RC-10"),
    ("double_backtick_span", "Show ``:rc:RC-11 and a ` tick`` inline.", "RC-11"),
    ("quoted_fence", "> ~~~\n> :rc:RC-12\n> ~~~", "RC-12"),
    ("nested_quoted_fence", "> > ```\n> > :rc:RC-13\n> > ```", "RC-13"),
    ("loose_list_paragraph", "- item\n\n    :rc:RC-14 is not supported.", "RC-14"),
    ("list_fence", "- item\n\n    ```\n    :rc:RC-15\n    ```", "RC-15"),
    ("admonition_fence", "!!! note\n    ```\n    :rc:RC-16\n    ```", "RC-16"),
    ("admonition_paragraph", "!!! note\n    :rc:RC-17 is not supported.", "RC-17"),
    ("details_paragraph", "??? note\n    :rc:RC-18 is not supported.", "RC-18"),
    ("inline_math", "$:rc:RC-19$", "RC-19"),
    ("definition_list_term", ":rc:RC-20\n: description", "RC-20"),
    ("blockquote", "> A quoted :rc:RC-21 is not a definition.", "RC-21"),
]


def _renders_anchor(tmp_path, source, code):
    _STATES.clear()
    (tmp_path / "p.md").write_text(
        "---\nid: TEST-PRD-001\ntype: prd\n---\n" + source,
        encoding="utf-8",
    )
    md = markdown.Markdown(
        extensions=_PROD_EXTS,
        extension_configs={
            "zensical_m16t": {"docs_dir": str(tmp_path), "page_src_override": "p.md"}
        },
    )
    return f'id="rc--TEST-PRD-001--{code}"' in md.convert(source)


@pytest.mark.parametrize("name, source, code", CONTEXTS, ids=[c[0] for c in CONTEXTS])
def test_scanner_agrees_with_renderer(tmp_path, name, source, code):
    (tmp_path / "p.md").write_text(
        "---\nid: TEST-PRD-001\ntype: prd\n---\n" + source,
        encoding="utf-8",
    )
    index, _duplicates = build_index(str(tmp_path))
    indexed = ("rc", "TEST-PRD-001/" + code) in index

    anchored = _renders_anchor(tmp_path, source, code)

    assert indexed == anchored, (
        f"{name}: scanner indexed={indexed} but renderer anchored={anchored}"
    )


def test_at_least_one_context_of_each_verdict_is_present():
    # Guard the guard: the fixture table must exercise both a true definition and
    # a rendered example, or the parity assertion above is vacuous.
    prose = "A requirement :rc:RC-01 in ordinary prose."
    fenced = "```\n:rc:RC-03\n```"
    idx_prose, _ = _build(prose)
    idx_fenced, _ = _build(fenced)
    assert ("rc", "TEST-PRD-001/RC-01") in idx_prose
    assert ("rc", "TEST-PRD-001/RC-03") not in idx_fenced


def _build(source):
    import pathlib
    import tempfile

    with tempfile.TemporaryDirectory() as d:
        pathlib.Path(d, "p.md").write_text(
            "---\nid: TEST-PRD-001\ntype: prd\n---\n" + source,
            encoding="utf-8",
        )
        return build_index(d)
