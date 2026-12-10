# Zensical renderer (`zensical_m16t`)

`zensical_m16t` is a Zensical / Python-Markdown extension powered by the same
Rust `m16t-core` engine. It turns requirement, decision, rule, and terminology
declarations into stable HTML anchors and converts typed references into
clickable links across your published site.

## Install

Download two matching wheels from the same
[GitHub Release](https://github.com/mbarakaja/m16t/releases):

1. The native `m16t_core` wheel matching your OS, architecture, and CPython
   version (3.11–3.14).
2. The universal `zensical_m16t` wheel (`py3-none-any`).

In a fresh virtual environment (with only your platform's native wheel in the
current directory):

```sh
python -m pip install ./m16t_core-0.0.1-*.whl ./zensical_m16t-0.0.1-py3-none-any.whl zensical
python -m pip check
```

Supported release targets are Linux x86-64 (Ubuntu 22.04 / glibc 2.35 baseline),
macOS Intel, and macOS Apple Silicon. Always keep `m16t_core` and
`zensical_m16t` on the exact same release version.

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
