"""Process-global glue between Zensical's per-page render and the Core index.

A fresh extension is constructed for every host page, so the semantic cache
lives at module scope. Invalidating it does not make the host re-render unchanged
consumer pages during incremental serve; a clean build is the correctness gate.
"""

from __future__ import annotations

import logging
import os

from .index import Entry, RenderingIndex, build_index, mtime_signature

log = logging.getLogger("zensical_m16t")


class IndexState:
    """Lazily built, source/config-invalidated index shared across pages."""

    def __init__(
        self,
        docs_dir: str,
        types: tuple[str, ...],
        strict: bool,
        config_root: str | None = None,
    ) -> None:
        self.docs_dir = docs_dir
        self.types = types
        self.strict = strict
        self.config_root = config_root
        self._signature: tuple | None = None
        self._index: dict[tuple[str, str], Entry] = {}
        self._fatal: str | None = None

    def resolve(self) -> RenderingIndex:
        """Return the current snapshot, retaining cached strict failures."""
        signature = (
            os.path.realpath(self.docs_dir),
            mtime_signature(self.docs_dir),
            self._config_mtime(),
            self.config_root,
            self.types,
            self.strict,
        )
        if signature != self._signature:
            self._index, duplicates = build_index(
                self.docs_dir, self.types, self.config_root
            )
            self._signature = signature
            self._fatal = self._report(duplicates)
        if self._fatal is not None:
            raise ValueError(f"zensical-m16t: {self._fatal}")
        return self._index

    def _config_mtime(self) -> int:
        root = self.config_root or self.docs_dir
        try:
            return os.stat(os.path.join(root, "m16t.toml")).st_mtime_ns
        except OSError:
            return 0

    def _report(self, duplicates) -> str | None:
        """Report snapshot-wide errors once per rebuild, not per consumer."""
        messages = []
        for duplicate in duplicates:
            if duplicate.kept is not None and duplicate.also is not None:
                messages.append(
                    f"duplicate {duplicate.kept.type} definition "
                    f"'{duplicate.identity}': {duplicate.kept.src}:{duplicate.kept.line} "
                    f"and {duplicate.also.src}:{duplicate.also.line}"
                )
            else:
                paths = ", ".join(duplicate.paths)
                messages.append(
                    f"duplicate {duplicate.kind} identity "
                    f"'{duplicate.identity}' in {paths}"
                )
        messages.extend(self._index.term_errors)
        messages.extend(self._index.guideline_errors)
        messages = list(dict.fromkeys(messages))
        if not messages:
            return None
        if self.strict:
            return "; ".join(messages)
        for message in messages:
            log.warning("zensical-m16t: %s", message)
        return None


# Rendering behavior is part of cache identity, not just the two roots.
_STATES: dict[
    tuple[str, str | None, tuple[str, ...], bool], IndexState
] = {}


def get_index_state(
    docs_dir: str,
    types: tuple[str, ...],
    strict: bool,
    config_root: str | None = None,
) -> IndexState:
    """Return shared state for the roots and behavior-affecting options."""
    docs_dir = os.path.realpath(docs_dir)
    config_root = os.path.realpath(config_root) if config_root else None
    types = tuple(types)
    key = (docs_dir, config_root, types, strict)
    state = _STATES.get(key)
    if state is None:
        state = IndexState(docs_dir, types, strict, config_root)
        _STATES[key] = state
    return state


def current_page_src(md) -> str | None:
    """Read page context from this Markdown render, never a stale global page."""
    if "rendering_context" not in md.preprocessors:
        return None
    context = md.preprocessors["rendering_context"]
    path = getattr(context.page, "path", None)
    return path.replace("\\", "/") if isinstance(path, str) else path
