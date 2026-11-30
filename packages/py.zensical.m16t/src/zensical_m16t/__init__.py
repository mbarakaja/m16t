"""Zensical / Python-Markdown extension for referenceable requirement- and
decision-code anchors and typed references.

Register in ``zensical.toml``::

    [project.markdown_extensions.zensical_m16t]

Author syntax:

- ``:rc:CTIA-8.1-001`` — **defines** a requirement code (emits the anchor).
- ``:rr:CTIA-8.1-001`` — a typed requirement reference.
- ``:dc:D1`` — defines a decision code.
- ``:dr:D1`` — a typed decision reference.
"""

from __future__ import annotations

from typing import Any

from .extension import RefCodeExtension

__all__ = ["RefCodeExtension", "makeExtension"]


def makeExtension(**kwargs: Any) -> RefCodeExtension:
    """Python-Markdown extension entry point."""
    return RefCodeExtension(**kwargs)
