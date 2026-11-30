"""Build the Zensical rendering index from the Rust workspace index."""

from __future__ import annotations

import os
from dataclasses import dataclass
from pathlib import Path, PurePosixPath
from typing import Any

from markdown.extensions.attr_list import AttrListTreeprocessor, get_attrs_and_remainder

from . import native
from .sigil import DEFAULT_TYPES, anchor_for


@dataclass(frozen=True)
class Entry:
    """One Core declaration prepared for HTML rendering."""

    type: str
    code: str
    qualified_id: str
    src: str
    anchor: str
    line: int
    preferred_term: str | None = None
    definition: str | None = None
    platform: str | None = None
    domain: str | None = None
    rule: bool = False


@dataclass(frozen=True)
class Duplicate:
    """One duplicate semantic identity reported to the runtime."""

    identity: str
    kind: str
    paths: tuple[str, ...]
    kept: Entry | None = None
    also: Entry | None = None


class RenderingIndex(dict[tuple[str, str], Entry]):
    """Rendering entries plus the unchanged authoritative workspace snapshot."""

    def __init__(self, snapshot: dict[str, Any]) -> None:
        super().__init__()
        self.snapshot = snapshot
        self.documents = {
            document["path"]: document for document in snapshot["documents"]
        }
        self.term_errors: list[str] = []
        self.guideline_errors: list[str] = []


def _renderable_source(docs_dir: str, src: str) -> bool:
    """Check the existing host/link adapter's rendered-content boundary."""
    path = PurePosixPath(src)
    if path.is_absolute() or ".." in path.parts or "\\" in src:
        return False
    # Supported Zensical link rewriting recognizes the literal .md suffix.
    if not src.endswith(".md"):
        return False
    root = Path(docs_dir).resolve()
    candidate = (root / src).resolve()
    return candidate.is_relative_to(root) and candidate.is_file()


def adapt_workspace_snapshot(
    docs_dir: str,
    result: dict[str, Any],
    types: tuple[str, ...] | list[str] = DEFAULT_TYPES,
) -> tuple[RenderingIndex, list[Duplicate]]:
    """Adapt Core's identities and resolution without reparsing Markdown."""
    enabled_types = set(types)
    index = RenderingIndex(result)
    duplicates: list[Duplicate] = []

    for declaration in result.get("declarations", []):
        type_ = "rc" if declaration["requirement"] else "dc"
        if type_ not in enabled_types:
            continue
        source = declaration["source"]
        document = index.documents.get(source["path"], {})
        is_guideline = (document.get("metadata", {}).get("document_type") or "").lower() in {"guide-eng", "guide-design"}
        if is_guideline and any(item["severity"] == "Error" for item in document.get("diagnostics", [])):
            continue
        qualified_id = declaration["qualified_id"]
        entry = Entry(
            type=type_,
            code=declaration["display_code"],
            rule=is_guideline and declaration["requirement"],
            qualified_id=qualified_id,
            src=source["path"],
            anchor=anchor_for(type_, qualified_id),
            line=source["range"]["start"]["line"] + 1,
        )
        key = (type_, qualified_id)
        if key in index:
            duplicates.append(
                Duplicate(
                    identity=qualified_id,
                    kind="requirement" if type_ == "rc" else "decision",
                    paths=(index[key].src, entry.src),
                    kept=index[key],
                    also=entry,
                )
            )
        else:
            index[key] = entry

    known_duplicate_keys = {
        (duplicate.kind, duplicate.identity) for duplicate in duplicates
    }
    for duplicate in result.get("duplicates", []):
        key = (duplicate["kind"], duplicate["identity"])
        if key in known_duplicate_keys:
            continue
        duplicates.append(
            Duplicate(
                identity=duplicate["identity"],
                kind=duplicate["kind"],
                paths=tuple(duplicate["paths"]),
            )
        )

    ambiguous_terms = {
        duplicate.identity
        for duplicate in duplicates
        if duplicate.kind == "term"
    }
    for declaration in result["term_declarations"]:
        identity = declaration["id"]
        source = declaration["source"]
        src = source["path"]
        if identity in ambiguous_terms:
            continue
        attribute_match = AttrListTreeprocessor.HEADER_RE.search(declaration["heading_markdown"])
        if attribute_match:
            attributes, remainder = get_attrs_and_remainder(attribute_match.group(1))
            custom_id = dict(attributes).get("id")
            if not remainder and custom_id is not None and custom_id != anchor_for("td", identity):
                index.term_errors.append(f"conflicting custom heading ID '{custom_id}' for term '{identity}'")
                continue
        if not _renderable_source(docs_dir, src):
            index.term_errors.append(
                f"non-renderable term target '{identity}' at {src}:"
                f"{source['range']['start']['line'] + 1}; "
                "the canonical source must be a rendered .md file inside docs_dir"
            )
            continue
        entry = Entry(
            type="td",
            code=identity,
            qualified_id=identity,
            src=src,
            anchor=anchor_for("td", identity),
            line=source["range"]["start"]["line"] + 1,
            preferred_term=declaration["preferred_term"],
            definition=declaration["definition"],
            platform=declaration["platform"],
            domain=declaration["domain"],
        )
        key = ("td", identity)
        if key in index:
            # Even an inconsistent native response cannot choose an occurrence.
            previous = index.pop(key)
            ambiguous_terms.add(identity)
            duplicates.append(
                Duplicate(
                    identity=identity,
                    kind="term",
                    paths=(previous.src, entry.src),
                )
            )
        else:
            index[key] = entry

    for path, diagnostics in result.get("diagnostics", {}).items():
        for diagnostic in diagnostics:
            kind = index.documents.get(path, {}).get("metadata", {}).get("document_type")
            if (kind or "").lower() in {"guide-eng", "guide-design"} and diagnostic["severity"] == "Error":
                start = diagnostic["range"]["start"]
                index.guideline_errors.append(
                    f"{path}:{start['line'] + 1}:{start['character'] + 1}: "
                    f"{diagnostic['code']}: {diagnostic['message']}"
                )
            if "term" not in diagnostic["code"].lower() and diagnostic["code"] != "wrong-kind-reference":
                continue
            start = diagnostic["range"]["start"]
            index.term_errors.append(
                f"{path}:{start['line'] + 1}:{start['character'] + 1}: "
                f"{diagnostic['code']}: {diagnostic['message']}"
            )

    for reference in result["term_references"]:
        identity = reference["id"]
        if reference["resolved"] and ("td", identity) in index:
            continue
        source = reference["source"]
        start = source["range"]["start"]
        index.term_errors.append(
            f"{source['path']}:{start['line'] + 1}:{start['character'] + 1}: "
            f"unresolved or non-renderable term reference '{identity}'"
        )

    return index, duplicates


def build_index(
    docs_dir: str,
    types: tuple[str, ...] | list[str] = DEFAULT_TYPES,
    config_root: str | None = None,
) -> tuple[RenderingIndex, list[Duplicate]]:
    """Build a rendering lookup from the authoritative Rust workspace index.

    Core owns grammar, discovery, eligibility, occurrence locations, and
    resolution. Python only adapts declarations into rendered page targets.
    """
    result = native.build_workspace_index(docs_dir, config_root)
    return adapt_workspace_snapshot(docs_dir, result, types)


def mtime_signature(docs_dir: str) -> frozenset[tuple[str, int]]:
    """Return a content-tree signature detecting edits, additions, and deletes."""
    items: set[tuple[str, int]] = set()
    for root, _dirs, files in os.walk(docs_dir):
        for name in files:
            if not name.lower().endswith(".md"):
                continue
            path = os.path.join(root, name)
            try:
                stat = os.stat(path)
            except OSError:
                continue
            items.add((os.path.relpath(path, docs_dir), stat.st_mtime_ns))
    return frozenset(items)
