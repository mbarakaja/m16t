# Zensical renderer (`zensical_m16t`)

`zensical_m16t` is a Zensical / Python-Markdown extension powered by the same
Rust `m16t-core` engine. It turns requirement, decision, rule, and terminology
declarations into stable HTML anchors and converts typed references into
clickable links across your published site.

## Install

With Zensical already installed, use the following once the PyPI release is
available:

```sh
python -m pip install zensical-m16t
python -m pip check
```

The extension is a pure Python wheel that pins `m16t-core` to its own release
version. Pip selects a compatible native wheel automatically; you do not need
Rust, Cargo, the m16t CLI, or the LSP. If you only need the Rust engine from
Python, [install `m16t-core` on its own](python.md#install).

## Supported platforms

The PyPI release matrix covers standard CPython **3.11, 3.12, 3.13, and 3.14**:

| Platform | Architectures |
| --- | --- |
| macOS | Intel (x86-64) and Apple Silicon (arm64) |
| Linux (glibc 2.17+) | x86-64 and ARM64 |
| Linux (musl 1.2+) | x86-64 and ARM64 |
| Windows | x64 |

Use an up-to-date pip to recognize the wheel tags. Other platforms, other
interpreters, and free-threaded CPython are outside the tested matrix.

## Configuration

Enable `zensical_m16t` in `zensical.toml`:

```toml
[project.markdown_extensions.zensical_m16t]
strict = true
# types       = ["rc", "dc"]  # requirement/decision types; terminology is always enabled
# docs_dir    = "docs"        # optional explicit content root
# config_root = "."           # optional workspace root containing m16t.toml
# css         = true          # inject metadata and badge styling
```

| Option | Default | Description |
| --- | --- | --- |
| `strict` | `false` | Fail the build on duplicates, unresolved or malformed references, invalid guidelines, and terminology errors across the workspace. |
| `types` | `["rc", "dc"]` | Enabled requirement/decision marker families. Terminology (`:td:`/`:tr:`) is always enabled. |
| `docs_dir` | Host content root | Optional explicit Markdown content root. |
| `config_root` | Workspace root | Optional directory containing `m16t.toml`. |
| `css` | `true` | Inject theme-aware styling for metadata blocks and badges (`false` disables CSS only, not HTML formatting). |

A complete runnable demo site lives in `examples/zensical/` in the repository.

## How content is rendered

Zensical loads `zensical_m16t` as a Python-Markdown extension. The extension
passes Markdown documents to `m16t_core`, whose PyO3 bindings return the Rust
engine's parsed records and workspace index as JSON. The Rust engine owns
parsing, validation, and reference resolution; the extension uses that data
in Markdown's rendering pipeline to insert anchors and links and report
errors. It never shells out to the CLI or language server.

Authored Markdown source is never modified. Only the generated HTML and derived
navigation/TOC labels are formatted:

- **Specification metadata blocks:** Typed pages (`prd`, `brd`, `trd`,
  `guide-eng`, `guide-design`) render an accessible metadata header displaying
  `id`, `status`, and `version` (plus `type` and `device` applicability on
  guidelines, where omitted `device` displays **Global**).
- **Requirement, decision, and rule anchors:** Declarations render as
  inline-code anchors with stable IDs such as
  `#rc--EXPORT-PRD-001--REQ-001` or `#dc--EXPORT-ADR-001--D1`. Typed `:rr:` and
  `:dr:` references link to those anchors; bare codes remain plain text.
- **Table header badges:** `:rt:Code` and `:dt:Code` in the first table-header
  cell render as `R` and `D` kind badges blended with the site theme's primary
  and accent hues.
- **Section prefixes (`:rcs:`):** In PRDs/BRDs/TRDs, `:rcs:` prefixes render as
  inline code badges with title-derived heading IDs. In guidelines, `:rcs:`
  headings receive stable `#rcs-<code>` anchors (such as `#rcs-1.1`) that
  survive title edits.
- **Terminology headings and links:** `:td:` headings render as ordinary
  human-readable headings with stable `#td--<global-id>` anchors (preserving
  dots and hyphens). `:tr:` references render as plain-text links labeled with
  the preferred term, resolved before TOC and permalink capture.
- **Terminology index (`::: speckit-terminology`):** Expands into a
  deterministically sorted table of preferred terms, canonical links, and
  definitions (or an explicit empty state when no active terms exist).

All generated links use source-relative `.md#anchor` targets so Zensical's own
link rewriter handles directory URLs, flat URLs, and non-root deployment bases.

## Strict mode and clean builds

- **Strict builds (`strict = true`):** Fail on duplicate IDs, unresolved or
  malformed references, invalid guideline pages, conflicting custom heading IDs,
  and terminology errors anywhere in the discovered workspace — even on pages
  not currently referenced elsewhere.
- **Non-strict builds:** Report errors and leave unresolved references visible
  as authored text without picking an arbitrary duplicate target.
- **Clean vs. incremental builds:** Use `zensical build --clean --strict` as
  your CI and cross-page correctness gate. During incremental `zensical serve`,
  editing a declaration on one page does not automatically force Zensical to
  re-render unchanged consumer pages.
