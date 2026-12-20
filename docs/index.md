# Markdown Specs Kit (m16t)

Writing product specs, architecture decisions, and team guidelines in Markdown
is great—until they grow. Headings get renamed, files move around, links quietly
break, and nobody can tell which technical decision actually satisfies which
product requirement.

**m16t** fixes that without making you leave Markdown. It adds lightweight
markers for requirements, decisions, guideline rules, and shared terms—giving
them stable IDs you can validate in CI, jump to in your editor, and render as
clickable links in your docs.

## Tools

- **[CLI (`m16t`)](tools/cli.md):** Validate metadata and markers, catch
  duplicate IDs and broken references, and query relationships across specs.
- **[Language server (`m16t-lsp`)](tools/lsp.md):** Get live diagnostics,
  completion, go-to-definition, and safe rename in any LSP-capable editor.
- **[Zensical extension (`zensical_m16t`)](tools/zensical.md):** Render stable
  anchors, badges, terminology tables, and clickable cross-document links on
  your docs site.
- **[Python bindings (`m16t_core`)](tools/python.md):** Parse documents and
  query workspace snapshots directly from Python.

See the [Zensical project](zensical/index.md) for the extension and its release
process.

Ready to try it? Head to [Getting started](getting-started.md) to install m16t
and link your first specs, check the [How-to](how-to.md) guide for authoring
examples, or browse the [Reference](reference/index.md).
