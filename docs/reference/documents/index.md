---
icon: lucide/files
---

# Documents

m16t supports seven explicit **traceability document types** declared via the
[`type`](../frontmatter.md#type) frontmatter field, alongside **ordinary
Markdown pages** that require no frontmatter at all.

## Supported document types

| `type` | Name | Purpose | Declarations & features |
| --- | --- | --- | --- |
| [`prd`](prd.md) | Product Requirements Document | Captures what users need and why. | Requirements ([`:rc:`](../markers.md#rc)), tables ([`:rt:`](../markers.md#rt)), scoped sections ([`:rcs:`](../markers.md#rcs)), decisions ([`:dc:`](../markers.md#dc)), optional `## Concepts` ([`:td:`](../markers.md#td)). |
| [`brd`](brd.md) | Business Requirements Document | Captures business goals, scope, and constraints. | Requirements ([`:rc:`](../markers.md#rc)), tables ([`:rt:`](../markers.md#rt)), scoped sections ([`:rcs:`](../markers.md#rcs)), decisions ([`:dc:`](../markers.md#dc)). |
| [`trd`](trd.md) | Technical Requirements Document | Describes how the system meets product or business requirements. | Requirements ([`:rc:`](../markers.md#rc)), tables ([`:rt:`](../markers.md#rt)), scoped sections ([`:rcs:`](../markers.md#rcs)), decisions ([`:dc:`](../markers.md#dc)). |
| [`adr`](adr.md) | Architecture Decision Record | Records an architectural or technical choice and its rationale. | Decisions ([`:dc:`](../markers.md#dc)), decision tables ([`:dt:`](../markers.md#dt)), requirements ([`:rc:`](../markers.md#rc)). |
| [`amendment`](amendment.md) | Specification Amendment | Records targeted changes or addenda to existing specifications. | Requirements ([`:rc:`](../markers.md#rc)), decisions ([`:dc:`](../markers.md#dc)). |
| [`guide-eng`](guide-eng.md) | Engineering Guideline | Captures reusable engineering standards and practices. | Rules ([`:rc:`](../markers.md#rc) `RNNN`), nested Rule Code Sections ([`:rcs:`](../markers.md#rcs)), optional [`device`](../frontmatter.md#device) applicability. |
| [`guide-design`](guide-design.md) | Design Guideline | Captures reusable UX and design standards. | Rules ([`:rc:`](../markers.md#rc) `RNNN`), nested Rule Code Sections ([`:rcs:`](../markers.md#rcs)), optional [`device`](../frontmatter.md#device) applicability. |

Document types are matched case-insensitively and canonicalized to lowercase in
metadata and CLI responses. Authored source files are never rewritten.

See the [Frontmatter catalog](../frontmatter.md) for all required and optional
frontmatter fields, lifecycle statuses, and validation rules.

## Ordinary Markdown pages

Pages without a [`type`](../frontmatter.md#type) or frontmatter block (such as
conceptual docs, READMEs, or navigation index pages) are treated as ordinary
Markdown. They can still declare canonical global terminology
([`:td:`](../markers.md#td)), reference terms ([`:tr:`](../markers.md#tr)), or
render a generated terminology index
([`::: speckit-terminology`](../markers.md#speckit-terminology)).

## Repository layout and discovery

m16t does not enforce a rigid directory structure. One common layout groups
specs by document type:

```text
docs/
├── prds/
│   ├── 003-export-to-csv.md
│   ├── 004-v1-mvp-launch/
│   │   └── index.md
│   └── archived/
│       └── 001-stripe-integration.md
├── brds/
│   └── 001-business-case/
│       └── index.md
├── trds/
│   ├── 001-websocket-event-bus.md
│   └── 002-inventory-db-schema/
│       └── index.md
└── guidelines/
    └── python/
        └── testing.md
```

Single-file documents can be stored as `NNN-slug.md`; multi-file documents can
use `NNN-slug/index.md` with supporting files beside `index.md`.

By default, m16t discovers Markdown files below the workspace root and
automatically skips hidden paths and common build/dependency directories. To
customize discovery, add an optional `m16t.toml` at the workspace root:

```toml title="examples/todo-app/m16t.toml" linenums="1"
--8<-- "examples/todo-app/m16t.toml"
```

Use paths or globs relative to the workspace root. The same discovery boundary
is shared by the CLI, language server, Python bindings, and Zensical renderer.
Excluded files are not indexed and do not supply vocabulary or declarations.
