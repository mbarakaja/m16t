"""Shared grammar for the reference-code sigil (v2 model).

A **definition** is written `:<type>:<CODE>` (no trailing marker). Types are
configurable; the two shipped types are ``rc`` (requirement code) and ``dc``
(decision code).

References use explicit ``:rr:`` and ``:dr:`` sigils. The definition grammar
is defined once here for the source scanner and inline processor; reference
resolution is delegated to the Rust m16t core and rendered by
``citation.CitationTreeprocessor``.
"""

from __future__ import annotations

import re

from . import native

# Default sigil types. Must never be a real pymdownx.emoji shortcode name.
DEFAULT_TYPES: tuple[str, ...] = ("rc", "dc")

# The outer sigil grammar is intentionally broad enough to consume a complete
# marker before its type-specific code is validated. This mirrors spec-index's
# two-stage extraction: find ``:(rc|dc):CODE``, then apply the authoritative
# requirement/decision grammar below.
_CODE = r"[A-Za-z0-9](?:[A-Za-z0-9._-]*[A-Za-z0-9])?"

# Keep these expressions aligned with spec-index's REQUIREMENT_ID_REGEX in
# tools/ts.cli.spec-index/src/lib/constants.ts. Explicit ``:rc:`` definitions
# use the same closed set of requirement-code grammars as the governance index.
_TABLE_REQUIREMENT_ID = r"CTIA-\d+\.\d+-\d{3,}[a-z]?|L[1-6]-\d{2,}|RC-\d{2,}"
_HOUSE_FR_REQUIREMENT_ID = r"FR-[A-Z][A-Z0-9]*-[A-Z][A-Z0-9]*-\d{3,}"
_INLINE_REQUIREMENT_ID = r"(?:BR|FR)-[A-Z]{1,2}-\d+\.\d+"
_HEADING_REQUIREMENT_ID = r"HORI-PRS-\d{4}"
REQUIREMENT_CODE_REGEX = re.compile(
    rf"^(?:{_TABLE_REQUIREMENT_ID}|{_HOUSE_FR_REQUIREMENT_ID}|"
    rf"{_INLINE_REQUIREMENT_ID}|{_HEADING_REQUIREMENT_ID})$"
)
DECISION_CODE_REGEX = re.compile(r"^D\d+$")


def anchor_for(type_: str, qualified_id: str) -> str:
    """Return a qualified HTML anchor for a Core identity.

    The semantic identity uses ``DOCUMENT-ID/CODE``. HTML anchors use a double
    hyphen in place of the slash so the fragment is URL- and CSS-friendly.
    """
    return f"{type_}--{qualified_id.replace('/', '--')}"


# Core qualifies both requirement and decision identities by document ID.
DECISION_TYPE = "dc"


def is_valid_definition_code(type_: str, code: str) -> bool:
    """Return whether ``code`` satisfies spec-index's grammar for ``type_``."""
    if type_ == "rc":
        if code.startswith("R") and "-" not in code:
            # New rule syntax is owned by Core, not a second Python grammar.
            return native.is_valid_code(True, code)
        return REQUIREMENT_CODE_REGEX.fullmatch(code) is not None
    if type_ == DECISION_TYPE:
        return DECISION_CODE_REGEX.fullmatch(code) is not None
    # Preserve the extension's configurable custom types; spec-index parity is
    # defined for the repository-owned ``rc`` and ``dc`` types.
    return True


def _types_alt(types: tuple[str, ...] | list[str]) -> str:
    return "|".join(re.escape(t) for t in types)


def definition_regex(
    types: tuple[str, ...] | list[str] = DEFAULT_TYPES,
) -> re.Pattern[str]:
    """Match a definition sigil ``:type:CODE`` (used by the scan and renderer)."""
    return re.compile(rf":(?P<type>{_types_alt(types)}):(?P<code>{_CODE})")
