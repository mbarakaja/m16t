"""Read document identity and display metadata from YAML frontmatter.

Decision codes are document-qualified (``<doc-id>-D<n>``), so the scanner and
renderer need the defining page's frontmatter ``id`` and ``type``. Typed
specification pages also expose their ``status`` and ``version``. This is a
deliberately tiny reader, so the package keeps its single ``markdown``
dependency and needs no YAML parser.
"""

from __future__ import annotations

import os

_QUOTES = "\"'"
DOCUMENT_TYPES = frozenset({"prd", "brd", "trd", "guide-eng", "guide-design"})
TERMINAL_STATUSES = frozenset({"superseded", "deprecated", "rejected"})


def _field(fm_lines: list[str], name: str) -> str | None:
    prefix = f"{name}:"
    for line in fm_lines:
        if line.startswith(prefix):
            value = line[len(prefix) :].strip().strip(_QUOTES).strip()
            return value or None
    return None


def parse_document_frontmatter(
    text: str,
) -> tuple[str | None, str | None, str | None, str | None, int]:
    """Return ``(id, type, status, version, body_start_line)`` for ``text``."""
    lines = text.split("\n")
    if not lines or lines[0].strip() != "---":
        return None, None, None, None, 0
    end = None
    for i in range(1, len(lines)):
        if lines[i].strip() in ("---", "..."):
            end = i
            break
    if end is None:  # unterminated frontmatter — treat as none
        return None, None, None, None, 0
    fm = [ln.strip() for ln in lines[1:end]]
    return (
        _field(fm, "id"),
        _field(fm, "type"),
        _field(fm, "status"),
        _field(fm, "version"),
        end + 1,
    )


def parse_definition_frontmatter(
    text: str,
) -> tuple[str | None, str | None, str | None, int]:
    """Return ``(doc_id, doc_type, status, body_start_line)`` for ``text``."""
    doc_id, doc_type, status, _version, body_start = parse_document_frontmatter(text)
    return doc_id, doc_type, status, body_start


def parse_frontmatter(text: str) -> tuple[str | None, str | None, int]:
    """Return the existing ``(doc_id, doc_type, body_start_line)`` API."""
    doc_id, doc_type, _status, body_start = parse_definition_frontmatter(text)
    return doc_id, doc_type, body_start


def split_for_scan(text: str) -> tuple[str | None, str | None, str]:
    """Return ``(doc_id, doc_type, scannable)`` where frontmatter is blanked.

    Frontmatter lines are replaced with blanks (newlines preserved) so the
    definition scan never matches inside them, and reported line numbers still
    point at the real body line.
    """
    doc_id, doc_type, body_start = parse_frontmatter(text)
    if body_start == 0:
        return doc_id, doc_type, text
    lines = text.split("\n")
    blanked = [
        (" " * len(line) if i < body_start else line) for i, line in enumerate(lines)
    ]
    return doc_id, doc_type, "\n".join(blanked)


def split_for_definition_scan(
    text: str,
) -> tuple[str | None, str | None, str | None, str]:
    """Return definition metadata plus frontmatter-blanked source."""
    doc_id, doc_type, status, body_start = parse_definition_frontmatter(text)
    if body_start == 0:
        return doc_id, doc_type, status, text
    lines = text.split("\n")
    blanked = [
        (" " * len(line) if i < body_start else line) for i, line in enumerate(lines)
    ]
    return doc_id, doc_type, status, "\n".join(blanked)


def page_meta(docs_dir: str, src: str) -> tuple[str | None, str | None]:
    """Read ``(doc_id, doc_type)`` from the page file at ``docs_dir/src``.

    Returns ``(None, None)`` if the file cannot be read (the renderer must never
    fail on introspection).
    """
    try:
        with open(os.path.join(docs_dir, src), encoding="utf-8") as handle:
            doc_id, doc_type, _ = parse_frontmatter(handle.read())
    except OSError:
        return None, None
    return doc_id, doc_type


def page_definition_meta(
    docs_dir: str, src: str
) -> tuple[str | None, str | None, str | None]:
    """Read the fields that govern whether a page may define codes."""
    try:
        with open(os.path.join(docs_dir, src), encoding="utf-8") as handle:
            doc_id, doc_type, status, _ = parse_definition_frontmatter(handle.read())
    except OSError:
        return None, None, None
    return doc_id, doc_type, status
