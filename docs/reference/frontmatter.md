# Frontmatter catalog

Frontmatter declares a document's identity, `type`, and metadata constraints.
These fields control how the parser, CLI, language server, and renderer treat
the file—including which markers and validation rules apply, whether its
declarations are active or terminal, and how it connects into the traceability
graph.

## Field summary

| Field | Required | Format | Description |
| --- | --- | --- | --- |
| [`id`](#id) | Yes | ASCII alphanumeric segments separated by `-` or `_` | Project-owned unique document ID. |
| [`type`](#type) | Yes | Supported document type | Explicit document type, independent of `id`. |
| [`title`](#title) | Yes | Non-empty string | Human-readable document title. |
| [`version`](#version) | Yes | `MAJOR.MINOR.PATCH` | Strict semantic version. |
| [`owner`](#owner) | Yes | Non-empty string | Team or person responsible for the document. |
| [`updated_at`](#updated_at) | Yes | `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SS[.fff][Z]` | Valid ISO 8601 date or date-time. |
| [`status`](#status) | Yes | Lowercase lifecycle status | Current document lifecycle state. |
| [`depends_on`](#depends_on) | No | Array of document IDs | Directed dependencies on other documents. |
| [`related_to`](#related_to) | No | Array of document IDs | Bidirectional links to related documents. |
| [`supersedes`](#supersedes) | No | Array of document IDs | Older documents replaced by this document. |
| [`device`](#device) | No (guidelines only) | Non-empty array of `web`, `phone`, `tablet` | Target form factors for guidelines. |

## Required fields

### `id`

Project-owned unique document identifier (for example `ORD-PRD-001` or
`guide-py-001`).

- Must contain ASCII letters or digits separated by hyphens (`-`) or
  underscores (`_`).
- No type or project prefix is required.
- Matched case-insensitively for uniqueness and reference resolution; authored
  spelling is preserved in frontmatter.

### `type`

Explicit document type, independent of `id`. Supported values:

`prd`, `brd`, `trd`, `adr`, `amendment`, `guide-eng`, `guide-design`

- Matched case-insensitively and canonicalized to lowercase in metadata and CLI
  output. Authored source files are never rewritten.
- See [Documents](documents/index.md#supported-document-types) for what each type
  represents and which markers it supports.

### `title`

Non-empty string giving the human-readable document title.

### `version`

Strict semantic version in `MAJOR.MINOR.PATCH` format.

- Leading zeroes (except `0` itself), prerelease suffixes, and build metadata
  are rejected.

### `owner`

Non-empty string identifying the team or person responsible for the document.

### `updated_at`

Valid ISO 8601 date or date-time:

- `YYYY-MM-DD`
- `YYYY-MM-DDTHH:MM:SS` (with optional fractional seconds `.fff` and optional
  trailing `Z`)

Calendar dates (including leap years) and clock values are validated. Numeric
timezone offsets such as `+02:00` are rejected.

### `status`

Lowercase lifecycle status:

- **Active / in-progress:** `draft`, `interview`, `drafting`, `in-review`,
  `review`, `ready`, `approved`, `published`
- **Terminal / inactive:** `superseded`, `deprecated`, `rejected`

Terminal documents do not supply active targets for rendering or rule
collection, though their declaration occurrences still participate in uniqueness
checks.

## Optional fields

### `depends_on`

Array of document IDs this document depends on (directed edge in the
traceability graph). Dependency cycles are reported as diagnostics.

### `related_to`

Array of related document IDs. Represented in both directions in the graph.

### `supersedes`

Array of older document IDs replaced by this document.

### `device`

Guideline-only (`guide-eng`, `guide-design`) array specifying form-factor
applicability.

- Allowed lowercase values: `web`, `phone`, `tablet`.
- Omit `device` for global applicability across all devices.
- Empty arrays (`device: []`), `null`, duplicates, unknown values, or use on
  non-guideline documents are validation errors.

## Example

```markdown
---
id: ORD-PRD-001
type: prd
title: Authentication Core
version: 1.0.0
owner: security-team
updated_at: 2025-01-01T00:00:00Z
status: draft
depends_on:
  - ORD-BRD-001
related_to: []
supersedes: []
---
```

## Parsing and validation rules

- Known scalar fields and array items must be YAML strings; unquoted `true`,
  `false`, `null`, `~`, or bare numbers (`123`, `1.0`) are rejected unless
  quoted.
- Empty relationship arrays must be written explicitly as `[]` (a bare key with
  no `-` items is rejected). Non-empty arrays accept inline `[a, b]` or block
  YAML list syntax.
- Duplicate frontmatter keys, YAML anchors, aliases, and tags are not supported.
- Unknown frontmatter fields (such as Zensical `tags`) are ignored by m16t.
- A document cannot list itself in `depends_on`, `related_to`, or `supersedes`,
  and every relationship target must resolve to an indexed document.
