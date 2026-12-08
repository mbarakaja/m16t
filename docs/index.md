# Markdown Specs Kit (m16t)

Writing product specs, architecture decisions, and team guidelines in Markdown
is great—until they grow. Headings get renamed, files move around, links quietly
break, and nobody can tell which technical decision actually satisfies which
product requirement.

**m16t** fixes that without making you leave Markdown. It adds lightweight
markers for requirements, decisions, guideline rules, and shared terms—giving
them stable IDs you can validate in CI, jump to in your editor, and render as
clickable links in your docs.

## Tools for writing, checking, and publishing

- **Rust CLI (`m16t`):** Validates document metadata and marker usage, reports
  duplicate IDs and unresolved references, and lets you query relationships
  across specs.
- **Language server (`m16t-lsp`):** Brings diagnostics, marker completion, and
  go-to-definition to editors that support the Language Server Protocol (LSP).
- **Zensical extension (`zensical_m16t`):** Renders marked content with anchors
  and turns references into clickable links on a published documentation site.

## Get started

1. Download the CLI and language server from [GitHub Releases](https://github.com/mbarakaja/m16t/releases)
   and put `m16t` and `m16t-lsp` on your `PATH`. For a source install, see the
   [repository README](https://github.com/mbarakaja/m16t#install).
2. Follow [Getting started](getting-started.md) to write a specification and
   validate its references.
3. Run `m16t validate` from your repository root. Use `m16t query graph <id>` to
   see how a requirement, decision, guideline rule, or term is connected.

## Where to go next

- [Getting started](getting-started.md): install m16t and build a minimal set of
  linked specifications.
- [Conventions](conventions/index.md): document types, frontmatter, requirements,
  decisions, guidelines, and terminology.
- [Tools](tools/index.md): CLI reference, language server (`m16t-lsp`), Zensical
  renderer (`zensical_m16t`), and Python bindings (`m16t_core`).
- [Release guide](releasing.md): build and verify release artifacts.
