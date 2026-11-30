"""Source-placement rules for explicit definition markers.

The source of truth is spec-index's ``extractExplicitSigilsFrom``.  A marker is
eligible only when its physical source line is one of the four forms that
spec-index accepts: table row, ATX heading, list item, or ordinary paragraph.
Markdown parsing still decides whether the marker is live content (rather than
code or a comment); this module only mirrors spec-index's placement gate.
"""

from __future__ import annotations

import re

_FENCE = re.compile(r"^\s*(```|~~~)")
_TABLE_PIPE = re.compile(r"(?<!\\)\|")
_INLINE_CODE = re.compile(r"``[^`]*``|`[^`]*`")
_HEADING = re.compile(r"^#{1,6}\s")
_LIST_ITEM = re.compile(r"^(?:[-*+]|\d+[.)])\s+")
_BLOCK_PREFIX = re.compile(r"^(?:>|!!!|\?\?\?|:::|<|#{1,6}\s|`{3}|~{3})")


def supported_definition_lines(text: str) -> frozenset[int]:
    """Return 1-based source lines accepted by spec-index's marker gate.

    Keep this intentionally line-oriented: spec-index determines placement from
    Markdown source, not from the rendered element tree.  The parsed Markdown
    scan separately prevents markers in code spans, fences, and comments from
    becoming definitions.
    """
    lines = text.split("\n")
    supported: set[int] = set()
    in_fence = False
    in_comment = False

    for i, raw in enumerate(lines):
        if _FENCE.match(raw):
            in_fence = not in_fence
            continue
        if in_fence:
            continue

        line = raw
        if in_comment:
            end = line.find("-->")
            if end == -1:
                continue
            line = line[end + 3 :]
            in_comment = False

        while True:
            start = line.find("<!--")
            if start == -1:
                break
            end = line.find("-->", start + 4)
            if end == -1:
                line = line[:start]
                in_comment = True
                break
            line = line[:start] + (" " * (end + 3 - start)) + line[end + 3 :]

        line = _INLINE_CODE.sub(" ", line)
        trimmed = line.strip()
        if not trimmed or line.startswith("    ") or line.startswith("\t"):
            continue

        table = bool(_TABLE_PIPE.search(line))
        heading = bool(_HEADING.match(trimmed))
        list_item = bool(_LIST_ITEM.match(trimmed))
        next_line = lines[i + 1].strip() if i + 1 < len(lines) else ""
        definition_term = bool(re.match(r"^:\s+", next_line))
        paragraph = (
            not table
            and not heading
            and not list_item
            and not definition_term
            and not _BLOCK_PREFIX.match(trimmed)
        )
        if table or heading or list_item or paragraph:
            supported.add(i + 1)

    return frozenset(supported)
