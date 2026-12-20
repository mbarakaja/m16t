---
id: ZENSICAL-EXT-TRD-001
type: trd
title: Extension architecture
version: 0.1.0
owner: zensical-ext-engineering
updated_at: 2026-12-20
status: draft
depends_on:
  - ZENSICAL-EXT-PRD-001
---

# Extension architecture

Establishes the architectural boundary between the Zensical extension and `m16t-core`, ensuring the extension remains a thin rendering layer over the shared Rust engine while integrating cleanly with stock Zensical.

## Requirements

### :rc:TECH-001 Delegate parsing, indexing, and validation to `m16t-core`

Delegate all `m16t` parsing, workspace discovery, reference resolution, and validation to the shared Rust `m16t-core` engine via in-process Python bindings (`m16t_core` built with PyO3).

??? info "How it works & reasoning"
    **How it works:** During a Zensical build, the extension passes workspace configuration and Markdown documents into `m16t_core` in-process. The Rust engine parses frontmatter, declarations, references, and terminology across the workspace and returns structured records and diagnostics to Python; the extension only uses those results to rewrite rendered HTML and report errors—never reimplementing `m16t` grammar rules in Python or spawning CLI/LSP subprocesses.

    **Reasoning:** Keeps `m16t-core` as the single source of truth so semantic and validation rules never drift between the CLI, LSP, and Zensical, without requiring users to install separate binaries.

### :rc:TECH-002 Maintain an identifier-derived public anchor contract

Emit deterministic, identifier-derived HTML fragment IDs for declared :tr:m16t.markup.semantic-element targets (satisfying :rr:ZENSICAL-EXT-PRD-001/REQ-004):

- Requirements and rules: `#rc--<DOC-ID>--<CODE>`
- Decisions: `#dc--<DOC-ID>--<CODE>`
- Guideline sections: `#rcs-<CODE>`
- Global terms: `#td--<global-id>`

??? info "Reasoning"
    External bookmarks and cross-site links depend on published fragment IDs; deriving them from `m16t` identifiers rather than Markdown heading slugs prevents links from breaking on wording edits and treats anchor format changes as breaking API changes.
