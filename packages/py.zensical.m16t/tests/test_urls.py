from __future__ import annotations

from zensical_m16t.urls import reference_href


def test_same_page_is_bare_fragment():
    assert reference_href("prd/08.md", "prd/08.md", "rc--X") == "#rc--X"


def test_cross_page_is_source_relative_md_link():
    # From a TRD page to the PRD that defines the code.
    href = reference_href(
        "product/nexxus/trd/T.md",
        "product/nexxus/prd/08.md",
        "rc--CTIA-8.1-001",
    )
    assert href == "../prd/08.md#rc--CTIA-8.1-001"


def test_same_directory():
    assert reference_href("prd/a.md", "prd/b.md", "rc--Y") == "b.md#rc--Y"
