# Documents and frontmatter

m16t distinguishes between **traceability documents** (specifications and
guidelines that declare a document ID and metadata in YAML frontmatter) and
**ordinary Markdown pages** (such as conceptual docs that can still define or
reference global terminology).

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

```toml
[workspace]
includes = ["docs/", "rfcs/"]
excludes = ["docs/drafts/", "**/archive/"]
```

Use paths or globs relative to the workspace root. The same discovery boundary
is shared by the CLI, language server, Python bindings, and Zensical renderer.
Excluded files are not indexed and do not supply vocabulary or declarations.

## Frontmatter contract

Every traceability document begins with a YAML frontmatter block delimited by
`---`.

### Required fields

| Field | Format | Description |
| --- | --- | --- |
| `id` | ASCII alphanumeric segments separated by `-` or `_` | Project-owned unique document ID (for example `ORD-PRD-001` or `guide-py-001`). No type or project prefix is required. |
| `type` | `prd`, `brd`, `trd`, `adr`, `amendment`, `guide-eng`, or `guide-design` | Explicit document type, independent of the ID. |
| `title` | Non-empty string | Human-readable document title. |
| `version` | `MAJOR.MINOR.PATCH` | Strict semantic version. Leading zeroes, prereleases, and build metadata are rejected. |
| `owner` | Non-empty string | Team or person responsible for the document. |
| `updated_at` | `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SS` | Last update date or date-time. Calendar values are validated. |
| `status` | Lifecycle status (see below) | Current document status. |

### Document types

- `prd` — Product requirements document
- `brd` — Business requirements document
- `trd` — Technical requirements document
- `adr` — Architecture decision record
- `amendment` — Specification amendment
- `guide-eng` — Engineering guideline
- `guide-design` — UX / design guideline

Document types are accepted case-insensitively and canonicalized to lowercase
in metadata and CLI responses. Authored source files are never rewritten.

### Lifecycle statuses

Supported `status` values:

- Active / in-progress: `draft`, `interview`, `drafting`, `in-review`, `review`, `ready`, `approved`, `published`
- Terminal / inactive: `superseded`, `deprecated`, `rejected`

Documents in terminal statuses (`superseded`, `deprecated`, `rejected`) do not
supply active targets for rendering or rule collection, though their declaration
occurrences still participate in uniqueness checks.

### Optional relationship fields

Documents can declare directed and bidirectional links to other documents using
arrays of document IDs:

- `depends_on`: documents this document depends on.
- `related_to`: related documents (represented in both directions in the graph).
- `supersedes`: older documents replaced by this document.

Guidelines also support an optional `device` array (`web`, `phone`, `tablet`).
See [Guidelines and rules](guidelines.md#device-applicability).

### Example frontmatter

```markdown
---
id: ORD-PRD-001
type: prd
title: Authentication Core
version: 1.0.0
owner: security-team
updated_at: 2025-01-01T00:00:00
status: draft
depends_on:
  - ORD-BRD-001
related_to: []
supersedes: []
---
```

## Validation rules

- Use `[]` for an explicitly empty array, or standard YAML list syntax.
- Duplicate frontmatter keys, YAML anchors, aliases, and tags are not supported.
- Unknown frontmatter fields (such as Zensical `tags`) are ignored by m16t.
- Document IDs are normalized case-insensitively for uniqueness and resolution,
  while authored spelling is preserved in frontmatter.
- A document cannot reference itself in `depends_on`, `related_to`, or
  `supersedes`.
- Every relationship target must resolve to an indexed document, and dependency
  cycles are reported as diagnostics.
