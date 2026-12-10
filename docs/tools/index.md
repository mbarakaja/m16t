# Tools and integrations

All m16t tools share a single Rust engine (`m16t-core`), so validation rules,
workspace discovery, and reference resolution behave identically in the
terminal, in your editor, in Python scripts, and on published documentation
sites.

- **[CLI reference (`m16t`)](cli.md):** Validate workspaces and documents,
  query traceability graphs and terminology, collect guideline rules, and
  perform atomic validated writes.
- **[Language server (`m16t-lsp`)](lsp.md):** Live diagnostics, completion,
  hover, go-to-definition, find references, rename, and `m16t.graphQuery` for
  editors and coding agents.
- **[Zensical renderer (`zensical_m16t`)](zensical.md):** Render stable HTML
  anchors, clickable cross-document links, metadata blocks, badges, and
  generated terminology tables.
- **[Python bindings (`m16t_core`)](python.md):** Parse documents, build
  workspace snapshots, and validate codes directly from Python.
