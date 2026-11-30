"""The Python-Markdown extension entry point."""

from __future__ import annotations

import importlib
import os
from collections.abc import Callable
from typing import Any

from markdown import Extension

from .citation import CitationTreeprocessor
from .presentation import PresentationTreeprocessor
from .processor import (
    DefinitionInlineProcessor,
    DefinitionPlacementTreeprocessor,
    DocumentMetadataTreeprocessor,
)
from .runtime import get_index_state
from .sigil import DEFAULT_TYPES, definition_regex
from .terminology import register_terminology

# Claim requirement/decision markers before emoji, but after inline code.
_DEF_PRIORITY = 175
_PLACEMENT_PRIORITY = 18
_CITE_PRIORITY = 10
_METADATA_PRIORITY = 25
# After citation anchoring and explicit attributes, before TOC (5).
_PRESENTATION_PRIORITY = 6


class RefCodeExtension(Extension):
    """Render Core declarations, typed references, and terminology discovery."""

    def __init__(self, **kwargs) -> None:
        self.config = {
            "types": [
                list(DEFAULT_TYPES),
                "Recognized requirement/decision sigil types (default: rc, dc).",
            ],
            "strict": [
                False,
                "Fail on duplicate identities, unresolved references, and term errors.",
            ],
            "docs_dir": [
                "",
                "Explicit docs directory; empty resolves from Zensical config.",
            ],
            "config_root": [
                "",
                "Optional workspace root containing m16t.toml.",
            ],
            "page_src_override": [
                "",
                "Docs-relative path of the current page (tests only).",
            ],
            "css": [
                True,
                "Inject theme-aware metadata and marker presentation CSS.",
            ],
        }
        super().__init__(**kwargs)

    def extendMarkdown(self, md) -> None:
        md.registerExtension(self)

        types = tuple(self.getConfig("types") or DEFAULT_TYPES)
        strict = bool(self.getConfig("strict"))
        docs_dir = self.getConfig("docs_dir") or _resolve_docs_dir()
        config_root = self.getConfig("config_root") or None
        page_src = self.getConfig("page_src_override") or None
        css = bool(self.getConfig("css"))

        state = get_index_state(docs_dir, types, strict, config_root)
        occurrences = register_terminology(md, state, page_src)

        definition = DefinitionInlineProcessor(
            definition_regex(types).pattern,
            md,
            docs_dir,
            page_src,
            types,
            state,
        )
        md.inlinePatterns.register(definition, "ref_code_def", _DEF_PRIORITY)
        placement = DefinitionPlacementTreeprocessor(
            md, docs_dir, page_src, types, state
        )
        md.treeprocessors.register(
            placement, "ref_code_definition_placement", _PLACEMENT_PRIORITY
        )
        metadata = DocumentMetadataTreeprocessor(md, docs_dir, page_src)
        md.treeprocessors.register(
            metadata, "m16t_document_metadata", _METADATA_PRIORITY
        )

        citation = CitationTreeprocessor(md, state, page_src_override=page_src)
        md.treeprocessors.register(citation, "ref_code_cite", _CITE_PRIORITY)

        presentation = PresentationTreeprocessor(md, css=css, state=state, page_src_override=page_src, occurrences=occurrences)
        md.treeprocessors.register(
            presentation, "m16t_presentation", _PRESENTATION_PRIORITY
        )


def _resolve_docs_dir() -> str:
    """Resolve the docs directory from the live Zensical config."""
    try:
        zensical_config = importlib.import_module("zensical.config")
    except ImportError as error:
        raise RuntimeError(
            "zensical-m16t: no Zensical config available; pass 'docs_dir' "
            "explicitly when using the extension outside a Zensical build."
        ) from error

    get_config: Callable[[], Any] = zensical_config.get_config
    config = get_config()
    if not config:
        raise RuntimeError(
            "zensical-m16t: no Zensical config available; pass 'docs_dir' "
            "explicitly when using the extension outside a Zensical build."
        )
    return os.path.join(config["root_dir"], config.get("docs_dir", "docs"))
