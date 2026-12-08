# Markdown Specs Kit (m16t)

m16t is a set of Markdown conventions for writing software and product
specifications. Markdown already describes structure and emphasis: `##` marks
a heading and `**text**` marks strong emphasis. m16t adds markers that describe
what content means in a specification: this heading defines a requirement, this
paragraph records a decision, or this sentence refers to a requirement in
another document.

## From product requirements to technical decisions

A product requirements document (PRD) can describe what users need, while a
technical requirements document (TRD) describes how the system will meet that
need. m16t lets you connect the two without replacing ordinary Markdown.

For example, a product spec with the document ID `EXPORT-PRD-001` can mark a
heading as a requirement:

```markdown
## Export reports as CSV :rc:REQ-001
```

A technical spec can then reference that requirement by its document ID and
requirement code:

```markdown
The export endpoint implements :rr:EXPORT-PRD-001/REQ-001.
```

The product heading can change without breaking the reference, as long as its
ID stays the same. The conventions also cover decisions, guideline rules, and
shared terminology.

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
