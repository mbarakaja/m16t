"""Display m16t markers without changing source or semantic indexing."""

from __future__ import annotations

import html
import logging
import re
import xml.etree.ElementTree as etree

from markdown.extensions.toc import (
    remove_fnrefs,
    render_inner_html,
    slugify,
    strip_tags,
    unique,
)
from markdown.treeprocessors import Treeprocessor

from .css import CSS
from .runtime import IndexState, current_page_src

log = logging.getLogger("zensical_m16t")

_HEADING_TAGS = {f"h{level}" for level in range(1, 7)}
_SECTION_PREFIX = re.compile(r"^:rcs:([0-9]+(?:\.[0-9]+)*)([ \t]+)")
_TABLE_MARKERS = {":rt:Code": ("rt", "R"), ":dt:Code": ("dt", "D")}
_STYLED_CLASSES = {"ref-code", "ref-ref", "m16t-document-metadata"}


class PresentationTreeprocessor(Treeprocessor):
    """Normalize display after anchoring and attributes, before TOC capture.

    Zensical derives navigation from TOC labels, inline HTML and IDs. This
    ordering keeps labels, fragment URLs and permalinks synchronized without
    rewriting the Markdown source consumed by Core.
    """

    def __init__(self, md, css: bool = True, state: IndexState | None = None, page_src_override: str | None = None, occurrences=None) -> None:
        super().__init__(md)
        self.css = css
        self.state = state
        self.page_src_override = page_src_override
        self.occurrences = occurrences

    def run(self, root: etree.Element) -> None:
        sections = set()
        guideline, approved = self._guideline_sections()
        projected = self.occurrences.section_elements if self.occurrences else {}
        consumed = set()
        for element in root.iter():
            if element.tag not in _HEADING_TAGS:
                continue
            if guideline:
                badge = next((child for child in element if child in projected), None)
                if badge is None:
                    continue
                code = projected[badge]["code"]
                if code not in approved:
                    continue
                sections.add(element)
                consumed.add(code)
                self._guideline_anchor(root, element, code, badge)
            elif self._section_heading(element):
                sections.add(element)
        if guideline and self.occurrences:
            expected = {section["code"] for section in self.occurrences.section_tokens.values()}
            for code in expected - consumed:
                self.occurrences._problem(f"non-renderable Rule Code Section {code}")
        if sections:
            self._heading_ids(root, sections)

        for table in root.iter("table"):
            self._table_header(table)

        if self.css and any(
            _STYLED_CLASSES.intersection(element.get("class", "").split())
            for element in root.iter()
        ):
            # Each conversion has a fresh root, even when Markdown is reused.
            # One injection path covers metadata and badges on untyped pages.
            style = etree.Element("style")
            style.text = CSS
            root.insert(0, style)

    def _guideline_sections(self):
        if self.state is None:
            return False, {}
        src = self.page_src_override or current_page_src(self.md)
        document = self.state.resolve().documents.get(src, {})
        kind = (document.get("metadata", {}).get("document_type") or "").lower()
        if kind not in {"guide-eng", "guide-design"}:
            return False, {}
        sections = document.get("rule_sections")
        if not isinstance(sections, list):
            raise RuntimeError("zensical-m16t requires a matching native binding with Rule Code Section support; rebuild m16t-core")
        if any(item["severity"] == "Error" for item in document.get("diagnostics", [])):
            return True, {}
        return True, {section["code"]: section for section in sections}

    def _guideline_anchor(self, root, heading, code, badge):
        anchor = f"rcs-{code}"
        conflicting = heading.get("id") not in (None, anchor) or any(
            node is not heading and node.get("id") == anchor for node in root.iter()
        )
        if conflicting:
            message = f"conflicting heading ID for Rule Code Section {code}; expected #{anchor}"
            if self.state.strict:
                raise ValueError(f"zensical-m16t: {message}")
            log.warning("zensical-m16t: %s", message)
            return
        heading.set("id", anchor)
        badge.set("aria-label", f"Rule Code Section {code}")
        badge.set("title", f"Rule Code Section {code}")

    def _section_heading(self, heading: etree.Element) -> bool:
        # Only literal leading text is syntax; child code/links stay literal.
        text = heading.text or ""
        match = _SECTION_PREFIX.match(text)
        if match is None:
            return False

        # Validate a visible title without reconstructing its inline markup.
        label = html.unescape(
            strip_tags(render_inner_html(remove_fnrefs(heading), self.md))
        )
        title = label[len(":rcs:") + len(match.group(1)):].strip()
        if title.startswith("- "):
            title = title[2:].strip()
        if not title or title == "-":
            return False

        code = etree.Element("code", {"class": "ref-code ref-code--rcs"})
        code.text = match.group(1)
        code.tail = match.group(2) + text[match.end():]
        heading.text = None
        heading.insert(0, code)
        return True

    def _heading_ids(
        self, root: etree.Element, sections: set[etree.Element]
    ) -> None:
        toc = (
            self.md.treeprocessors["toc"]
            if "toc" in self.md.treeprocessors
            else None
        )
        make_slug = toc.slugify if toc is not None else slugify
        separator = toc.sep if toc is not None else "-"
        used_ids = {
            element.attrib["id"]
            for element in root.iter()
            if "id" in element.attrib
        }

        for heading in root.iter():
            if heading.tag not in _HEADING_TAGS or "id" in heading.attrib:
                continue
            if toc is None and heading not in sections:
                continue

            # Allocate in document order, including ordinary headings, just as
            # TOC does. Otherwise a later section could steal an earlier slug.
            label = strip_tags(render_inner_html(remove_fnrefs(heading), self.md))
            identifier = make_slug(html.unescape(label), separator)
            if heading in sections:
                identifier = "rcs-" + identifier
            heading.set("id", unique(identifier, used_ids))

    @staticmethod
    def _table_header(table: etree.Element) -> None:
        row = table.find("./thead/tr")
        if row is None or not len(row):
            return
        cell = row[0]

        # Citation processing has already consumed the raw header marker.
        # Do not flatten protected code/links, other columns or body cells.
        if cell.tag != "th" or len(cell) or cell.text not in _TABLE_MARKERS:
            return

        kind, letter = _TABLE_MARKERS[cell.text]
        code = etree.Element("code", {"class": f"ref-code ref-code--{kind}"})
        code.text = letter
        code.tail = " Code"
        cell.text = None
        cell.insert(0, code)
