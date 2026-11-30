"""Inline processor: turn a definition sigil ``:type:CODE`` into an anchor.

References are handled separately by ``citation.CitationTreeprocessor``;
this processor only renders definitions.
"""

from __future__ import annotations

import importlib
import os
import xml.etree.ElementTree as etree
from collections import defaultdict, deque

from markdown.inlinepatterns import InlineProcessor
from markdown.treeprocessors import Treeprocessor

from .frontmatter import DOCUMENT_TYPES, parse_document_frontmatter, split_for_scan
from .runtime import IndexState, current_page_src
from .scan import discover_definition_occurrences
from .sigil import DECISION_TYPE, is_valid_definition_code


class DocumentMetadataTreeprocessor(Treeprocessor):
    """Render typed specification metadata before the page body."""

    def __init__(self, md, docs_dir: str, page_src_override: str | None) -> None:
        super().__init__(md)
        self.docs_dir = docs_dir
        self.page_src_override = page_src_override

    def run(self, root) -> None:
        src = self.page_src_override or current_page_src(self.md)
        if not src:
            return
        try:
            with open(os.path.join(self.docs_dir, src), encoding="utf-8") as handle:
                text = handle.read()
                metadata = parse_document_frontmatter(text)
        except OSError:
            return

        doc_id, doc_type, status, version, _body_start = metadata
        if not doc_type or doc_type.lower() not in DOCUMENT_TYPES:
            return

        container = etree.Element(
            "div",
            {
                "class": "m16t-document-metadata",
                "role": "group",
                "aria-label": "Document metadata",
            },
        )
        fields = [("ID", doc_id), ("STATUS", status), ("VERSION", version)]
        if doc_type.lower() in {"guide-eng", "guide-design"}:
            native_metadata = importlib.import_module("zensical_m16t.native").parse_document(src, text)["metadata"]
            devices = native_metadata.get("device")
            fields.extend([
                ("TYPE", doc_type),
                ("DEVICE", "Global" if devices is None else (", ".join(devices) or "Invalid")),
            ])
        for label, value in fields:
            item = etree.SubElement(
                container, "span", {"class": "m16t-document-metadata__item"}
            )
            etree.SubElement(
                item, "span", {"class": "m16t-document-metadata__label"}
            ).text = label
            etree.SubElement(
                item, "code", {"class": "m16t-document-metadata__value"}
            ).text = value or "—"
        root.insert(0, container)


class DefinitionInlineProcessor(InlineProcessor):
    """``:rc:CTIA-8.1-001`` -> ``<code class="ref-code ref-code--rc" id="rc--…">``.

    Rendered as inline code (`<code>`), so a definition looks like `` `CODE` ``
    and is also the anchor. Decision codes (``:dc:``) are document-qualified: the
    anchor id carries the current page's frontmatter ``id`` (``dc--ENG-ADR-001-D1``)
    while the visible text stays the short code (``D1``).
    """

    def __init__(
        self,
        pattern,
        md,
        docs_dir: str = "",
        page_src_override: str | None = None,
        types: tuple[str, ...] = ("rc", "dc"),
        state: IndexState | None = None,
    ) -> None:
        super().__init__(pattern, md)
        self.docs_dir = docs_dir
        self.page_src_override = page_src_override
        self.types = types
        self.state = state

    def _current_page_src(self) -> str | None:
        return self.page_src_override or current_page_src(self.md)

    def _entry(self, type_: str, code: str):
        src = self._current_page_src()
        if not src or self.state is None:
            return None
        index = self.state.resolve()
        normalized_code = code.upper()
        return next(
            (
                entry
                for entry in index.values()
                if entry.type == type_
                and entry.src == src
                and entry.code.upper() == normalized_code
            ),
            None,
        )

    @staticmethod
    def _literal(text: str) -> etree.Element:
        el = etree.Element("span")
        el.set("class", "ref-code-literal")
        el.text = text
        return el

    def handleMatch(self, m, data):
        type_ = m.group("type")
        code = m.group("code")
        valid = is_valid_definition_code(type_, code)
        if type_ in ("rc", DECISION_TYPE):
            valid = bool(
                importlib.import_module("zensical_m16t.native").is_valid_code(
                    type_ == "rc", code
                )
            )
        if not valid:
            return self._literal(m.group(0)), m.start(0), m.end(0)
        entry = self._entry(type_, code)
        if entry is None:
            return self._literal(m.group(0)), m.start(0), m.end(0)
        el = etree.Element("code")
        el.set("class", f"ref-code ref-code--{type_}")
        el.set("id", entry.anchor)
        if entry.rule:
            el.set("aria-label", f"Rule Code {code}")
            el.set("title", f"Rule Code {code}")
        el.set("data-ref-code-type", type_)
        el.set("data-ref-code-source", code)
        el.text = code
        return el, m.start(0), m.end(0)


class DefinitionPlacementTreeprocessor(Treeprocessor):
    """Apply spec-index's source placement verdicts to rendered markers."""

    def __init__(
        self,
        md,
        docs_dir: str,
        page_src_override: str | None,
        types: tuple[str, ...],
        state: IndexState,
    ) -> None:
        super().__init__(md)
        self.docs_dir = docs_dir
        self.page_src_override = page_src_override
        self.types = types
        self.state = state

    def run(self, root) -> None:
        queues = defaultdict(deque)
        src = self.page_src_override or current_page_src(self.md)
        if src:
            try:
                with open(os.path.join(self.docs_dir, src), encoding="utf-8") as handle:
                    text = handle.read()
                _doc_id, _doc_type, body = split_for_scan(text)
                native = importlib.import_module("zensical_m16t.native")
                document = native.parse_document(src, text)
            except OSError:
                body = ""
                document = {"declarations": []}
            native_locations = defaultdict(deque)
            for declaration in document.get("declarations", []):
                type_ = "rc" if declaration["requirement"] else DECISION_TYPE
                code = declaration["display_code"]
                line = declaration["source"]["range"]["start"]["line"] + 1
                native_locations[(type_, code.upper())].append(line)
            for occurrence in discover_definition_occurrences(body, self.types):
                locations = native_locations[(occurrence.type, occurrence.code.upper())]
                supported = bool(locations and locations[0] == occurrence.line)
                if supported:
                    locations.popleft()
                queues[(occurrence.type, occurrence.code)].append(supported)
        self._visit(root, queues)

    def _visit(self, parent, queues) -> None:
        for child in list(parent):
            type_ = child.get("data-ref-code-type")
            code = child.get("data-ref-code-source")
            if type_ is not None and code is not None:
                queue = queues[(type_, code)]
                supported = queue.popleft() if queue else False
                if supported:
                    child.attrib.pop("data-ref-code-type", None)
                    child.attrib.pop("data-ref-code-source", None)
                else:
                    child.tag = "span"
                    child.attrib.clear()
                    child.set("class", "ref-code-literal")
                    child.text = f":{type_}:{code}"
            self._visit(child, queues)
