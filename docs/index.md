# Markdown Specs Kit (m16t)

m16t gives Markdown requirements, decisions, guideline rules, and terms stable
IDs so you can link them across files and check those links as your specs change.

## Get started

1. Download the CLI and language server from [GitHub Releases](https://github.com/mbarakaja/m16t/releases)
   and put `m16t` and `m16t-lsp` on your `PATH`. For a source install, see the
   [repository README](https://github.com/mbarakaja/m16t#install).
2. Follow the [user guide](user/m16t.md) to structure a specification and choose
   which Markdown files m16t should discover.
3. Run `m16t validate` from your repository root. Use `m16t query graph <id>` to
   see how a requirement, decision, guideline rule, or term is connected.

## Where to go next

- [User guide](user/m16t.md): Markdown syntax, workspace discovery, CLI commands,
  and editor integration.
- [Zensical renderer](https://github.com/mbarakaja/m16t/tree/HEAD/packages/py.zensical.m16t#readme):
  render traceability links and anchors on a documentation site.
- [Python bindings](https://github.com/mbarakaja/m16t/tree/HEAD/packages/py.m16t.core#readme):
  use the m16t engine from Python.
- [Release guide](releasing.md): build and verify release artifacts.
