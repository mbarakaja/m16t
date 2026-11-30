"""Discover definitions through parsed Markdown plus spec-index placement.

The index and renderer share two load-bearing rules: Python-Markdown must expose
the sigil to the definition inline processor, and its physical source line must
pass the same placement gate as spec-index. A source-text stripper alone cannot
identify live content reliably inside fenced code, blockquotes, lists,
admonitions, details, and other Markdown containers.

This module performs an isolated Markdown parse with the production structural
extensions and registers a collector at the real definition priority. Source
occurrences are temporarily replaced with unique grammar-valid tokens so the
collector can retain exact line numbers. The placement verdict comes from the
source-level rules mirrored in ``placement.py``. The transformed tree is
discarded.
"""

from __future__ import annotations

import re
import xml.etree.ElementTree as etree
from dataclasses import dataclass
from functools import lru_cache

import markdown
from markdown.inlinepatterns import InlineProcessor
from markdown.treeprocessors import Treeprocessor

from .placement import supported_definition_lines
from .sigil import definition_regex, is_valid_definition_code

# Keep this equal to extension._DEF_PRIORITY without importing extension.py and
# creating an index/renderer dependency cycle.
_DEFINITION_PRIORITY = 175
_PLACEMENT_PRIORITY = 18

# Extensions that determine whether source reaches inline processing in the
# production Zensical configuration. Presentation-only extensions are omitted.
_STRUCTURAL_EXTENSIONS = (
    "abbr",
    "admonition",
    "attr_list",
    "def_list",
    "footnotes",
    "md_in_html",
    "tables",
    "pymdownx.arithmatex",
    "pymdownx.betterem",
    "pymdownx.caret",
    "pymdownx.details",
    "pymdownx.emoji",
    "pymdownx.highlight",
    "pymdownx.inlinehilite",
    "pymdownx.keys",
    "pymdownx.magiclink",
    "pymdownx.mark",
    "pymdownx.smartsymbols",
    "pymdownx.superfences",
    "pymdownx.tabbed",
    "pymdownx.tasklist",
    "pymdownx.tilde",
)

_FENCE = re.compile(r"^\s*(```|~~~)")


@dataclass(frozen=True)
class Definition:
    """One structurally live definition found in a page body."""

    type: str
    code: str
    line: int


@dataclass(frozen=True)
class DefinitionOccurrence:
    """One structurally live marker and its spec-index placement verdict."""

    type: str
    code: str
    line: int
    supported: bool


def _token_prefix(text: str) -> str:
    prefix = "ZRCLOC"
    while prefix in text:
        prefix += "X"
    return prefix


def _annotate_sigils(
    text: str, types: tuple[str, ...] | list[str]
) -> tuple[str, dict[str, Definition]]:
    """Replace every source sigil code with a unique location token."""
    regex = definition_regex(types)
    prefix = _token_prefix(text)
    occurrences: dict[str, Definition] = {}
    serial = 0

    def replace(match: re.Match[str]) -> str:
        nonlocal serial
        serial += 1
        token = f"{prefix}{serial:08d}"
        occurrences[token] = Definition(
            type=match.group("type"),
            code=match.group("code"),
            line=text.count("\n", 0, match.start()) + 1,
        )
        return f":{match.group('type')}:{token}"

    return regex.sub(replace, text), occurrences


class _DefinitionCollector(InlineProcessor):
    def __init__(self, pattern, md, occurrences, found) -> None:
        super().__init__(pattern, md)
        self.occurrences = occurrences
        self.found = found

    def handleMatch(self, m, data):  # noqa: N802 - Python-Markdown API
        occurrence = self.occurrences.get(m.group("code"))
        el = etree.Element("span")
        el.text = occurrence.code if occurrence is not None else m.group("code")
        if occurrence is not None:
            el.set("data-ref-code-token", m.group("code"))
        return el, m.start(0), m.end(0)


class _PlacementCollector(Treeprocessor):
    def __init__(self, md, occurrences, found, supported_lines) -> None:
        super().__init__(md)
        self.occurrences = occurrences
        self.found = found
        self.supported_lines = supported_lines

    def run(self, root) -> None:  # noqa: N802 - Python-Markdown API
        self._visit(root)

    def _visit(self, parent) -> None:
        for child in list(parent):
            token = child.get("data-ref-code-token")
            if token is not None:
                occurrence = self.occurrences.get(token)
                if occurrence is not None:
                    self.found.append(
                        DefinitionOccurrence(
                            type=occurrence.type,
                            code=occurrence.code,
                            line=occurrence.line,
                            supported=(
                                occurrence.line in self.supported_lines
                                and is_valid_definition_code(
                                    occurrence.type, occurrence.code
                                )
                            ),
                        )
                    )
            self._visit(child)


class _DiscoveryExtension(markdown.Extension):
    def __init__(
        self,
        types,
        occurrences,
        found,
        supported_lines,
    ) -> None:
        super().__init__()
        self.types = types
        self.occurrences = occurrences
        self.found = found
        self.supported_lines = supported_lines

    def extendMarkdown(self, md) -> None:  # noqa: N802 - Python-Markdown API
        collector = _DefinitionCollector(
            definition_regex(self.types).pattern,
            md,
            self.occurrences,
            self.found,
        )
        md.inlinePatterns.register(collector, "ref_code_discovery", _DEFINITION_PRIORITY)
        placement = _PlacementCollector(
            md, self.occurrences, self.found, self.supported_lines
        )
        md.treeprocessors.register(
            placement, "ref_code_placement_discovery", _PLACEMENT_PRIORITY
        )


@lru_cache(maxsize=256)
def _discover_explicit_cached(
    text: str, types: tuple[str, ...]
) -> tuple[DefinitionOccurrence, ...]:
    annotated, occurrences = _annotate_sigils(text, types)
    found: list[DefinitionOccurrence] = []
    discovery = _DiscoveryExtension(
        types,
        occurrences,
        found,
        supported_definition_lines(text),
    )
    parser = markdown.Markdown(extensions=[*_STRUCTURAL_EXTENSIONS, discovery])
    parser.convert(annotated)
    return tuple(found)


def discover_definition_occurrences(
    text: str,
    types: tuple[str, ...] | list[str],
) -> list[DefinitionOccurrence]:
    """Return live explicit markers with their spec-index placement verdict."""
    return list(_discover_explicit_cached(text, tuple(types)))


def discover_definitions(
    text: str,
    types: tuple[str, ...] | list[str],
) -> list[Definition]:
    """Return definitions accepted by parsed Markdown and spec-index placement."""
    result = [
        Definition(item.type, item.code, item.line)
        for item in discover_definition_occurrences(text, types)
        if item.supported
    ]
    return result
