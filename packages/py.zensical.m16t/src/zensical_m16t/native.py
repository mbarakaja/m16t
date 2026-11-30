"""Access the Rust m16t core used as the semantic authority."""

from __future__ import annotations

import importlib
import json
from typing import Any

_TERMINOLOGY_FIELDS = ("term_declarations", "term_references")
_COMPATIBILITY_ERROR = (
    "zensical-m16t requires m16t-core with terminology support; "
    "install the matching native binding release"
)


def _module():
    try:
        return importlib.import_module("m16t_core")
    except ImportError as error:
        raise RuntimeError(
            "zensical-m16t requires the m16t-core wheel; install the "
            "matching binding release before enabling the extension"
        ) from error


def _parse_json_response(parsed: str, expected: type[dict[str, Any]]) -> dict[str, Any]:
    try:
        value = json.loads(parsed)
    except (TypeError, ValueError) as error:
        raise RuntimeError(
            "zensical-m16t: invalid response from m16t-core"
        ) from error
    if not isinstance(value, expected):
        raise TypeError("zensical-m16t: m16t-core returned an invalid value")
    _require_terminology(value)
    for document in value.get("documents", []):
        _require_terminology(document)
    return value


def _require_terminology(value: dict[str, Any]) -> None:
    if not isinstance(value, dict) or any(
        not isinstance(value.get(field), list) for field in _TERMINOLOGY_FIELDS
    ):
        raise RuntimeError(_COMPATIBILITY_ERROR)


def parse_document(path: str, text: str) -> dict[str, Any]:
    """Parse a Markdown document through the installed Rust binding."""
    return _parse_json_response(_module().parse_document_json(path, text), dict)


def build_workspace_index_from_documents(
    documents: list[dict[str, str]],
) -> dict[str, Any]:
    """Build a deterministic workspace index from path/text records."""
    return _parse_json_response(
        _module().build_workspace_index_from_documents(documents), dict
    )


def build_workspace_index(
    content_root: str, config_root: str | None = None
) -> dict[str, Any]:
    """Build a deterministic workspace index from a filesystem content root."""
    return _parse_json_response(
        _module().build_workspace_index(content_root, config_root), dict
    )


def is_valid_code(requirement: bool, code: str) -> bool:
    """Validate a code through the installed Rust binding."""
    return bool(_module().is_valid_code(requirement, code))


def is_valid_term_id(value: str) -> bool:
    """Validate a global term ID without normalizing or parsing it in Python."""
    validator = getattr(_module(), "is_valid_term_id", None)
    if validator is None:
        raise RuntimeError(_COMPATIBILITY_ERROR)
    return bool(validator(value))
