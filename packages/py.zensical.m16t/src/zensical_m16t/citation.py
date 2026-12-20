"""Render typed m16t references using the Rust Core workspace index."""

from __future__ import annotations

import importlib
import logging
import os
import re
import xml.etree.ElementTree as etree
from collections import defaultdict, deque

from markdown.treeprocessors import Treeprocessor

from .runtime import IndexState, current_page_src
from .urls import reference_href

log = logging.getLogger("zensical_m16t")

_SKIP_TAGS = {"a", "code", "pre", "h1", "h2", "h3", "h4", "h5", "h6"}
_TYPED_REFERENCE = re.compile(
    r"(?<![A-Za-z0-9])(?P<marker>:rr:|:dr:)"
    r"(?P<target>[A-Za-z0-9](?:[A-Za-z0-9._/-]*[A-Za-z0-9])?)"
    r"(?![A-Za-z0-9])"
)


class CitationTreeprocessor(Treeprocessor):
    """Link typed references whose semantic targets came from Rust Core."""

    def __init__(
        self,
        md,
        state: IndexState,
        *,
        page_src_override: str | None = None,
    ) -> None:
        super().__init__(md)
        self.state = state
        self.page_src_override = page_src_override

    def run(self, root: etree.Element) -> None:
        index = self.state.resolve()
        from_src = self.page_src_override or current_page_src(self.md)
        self._anchor_table_declarations(root, index, from_src)
        references = self._native_references(index, from_src)
        self._link_typed_references(root, index, from_src, references)

    @staticmethod
    def _entry_for_source(index, type_, src, code):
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

    def _anchor_table_declarations(self, root, index, from_src) -> None:
        """Render plain codes from valid Core-recognized traceability tables."""
        if not from_src:
            return
        for table in root.iter("table"):
            rows = table.findall(".//tr")
            if not rows:
                continue
            header_cells = list(rows[0])
            if not header_cells:
                continue
            marker = "".join(header_cells[0].itertext()).strip()
            if marker not in (":rt:Code", ":dt:Code"):
                continue
            type_ = "rc" if marker == ":rt:Code" else "dc"
            for row in rows[1:]:
                cells = list(row)
                if not cells:
                    continue
                code = "".join(cells[0].itertext()).strip()
                entry = self._entry_for_source(index, type_, from_src, code)
                if entry is None:
                    continue
                cell = cells[0]
                cell.text = None
                for child in list(cell):
                    cell.remove(child)
                code_el = etree.SubElement(cell, "code")
                code_el.set("class", f"ref-code ref-code--{type_}")
                code_el.set("id", entry.anchor)
                code_el.text = code

    def _native_references(self, index, from_src):
        if not from_src:
            return defaultdict(deque)
        document = index.documents.get(from_src)
        if document is None:
            try:
                with open(
                    os.path.join(self.state.docs_dir, from_src), encoding="utf-8"
                ) as handle:
                    text = handle.read()
                document = importlib.import_module(
                    "zensical_m16t.native"
                ).parse_document(from_src, text)
            except OSError:
                return defaultdict(deque)
        references = defaultdict(deque)
        for reference in document.get("references", []):
            marker = ":rr:" if reference["requirement"] else ":dr:"
            key = (marker, reference["raw"].upper())
            references[key].append(reference)
        return references

    def _link_typed_references(self, root, index, from_src, references) -> None:
        unresolved = []
        self._walk_typed_references(root, index, from_src, references, unresolved)
        if not unresolved:
            return
        message = "unresolved typed reference(s): " + ", ".join(sorted(set(unresolved)))
        if self.state.strict:
            raise ValueError(f"zensical-m16t: {message}")
        log.warning("zensical-m16t: %s", message)

    def _walk_typed_references(
        self, el, index, from_src, references, unresolved
    ) -> None:
        if self._skip(el):
            return
        original = list(el)
        if el.text:
            self._link_typed_text(el, None, index, from_src, references, unresolved)
        for child in original:
            self._walk_typed_references(child, index, from_src, references, unresolved)
            if child.tail:
                self._link_typed_text(
                    el, child, index, from_src, references, unresolved
                )

    def _link_typed_text(
        self, parent, after, index, from_src, references, unresolved
    ) -> None:
        text = parent.text if after is None else after.tail
        if not text:
            return
        matches = list(_TYPED_REFERENCE.finditer(text))
        if not matches:
            return
        nodes = []
        pos = 0
        for match in matches:
            nodes.append(text[pos : match.start()])
            marker = match.group("marker")
            target = match.group("target")
            key = (marker, target.upper())
            reference = references[key].popleft() if references[key] else None
            entry = self._typed_reference_entry(reference, index)
            if reference is None or entry is None:
                if reference is not None:
                    unresolved.append(match.group(0))
                nodes.append(match.group(0))
            else:
                nodes.append(self._link(target, entry, from_src))
            pos = match.end()
        nodes.append(text[pos:])
        if after is None:
            parent.text = nodes[0]
            insert_at = 0
        else:
            after.tail = nodes[0]
            insert_at = list(parent).index(after) + 1
        for node in nodes[1:]:
            if isinstance(node, str):
                if insert_at == 0:
                    parent.text = (parent.text or "") + node
                else:
                    previous = list(parent)[insert_at - 1]
                    previous.tail = (previous.tail or "") + node
                continue
            parent.insert(insert_at, node)
            insert_at += 1

    @staticmethod
    def _typed_reference_entry(reference, index):
        if reference is None or not reference.get("target_id"):
            return None
        type_ = "rc" if reference["requirement"] else "dc"
        return index.get((type_, reference["target_id"]))

    def _skip(self, el: etree.Element) -> bool:
        if el.tag in _SKIP_TAGS:
            return True
        cls = el.get("class", "")
        return "ref-code" in cls or "ref-ref" in cls

    @staticmethod
    def _link(code, entry, from_src) -> etree.Element:
        href = (
            reference_href(from_src, entry.src, entry.anchor)
            if from_src
            else f"#{entry.anchor}"
        )
        link = etree.Element("a")
        link.set("class", f"ref-ref ref-ref--{entry.type}")
        link.set("href", href)
        code_el = etree.SubElement(link, "code")
        code_el.text = code
        return link
