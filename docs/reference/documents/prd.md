# PRD (`prd`)

A **Product Requirements Document** (`type: prd`) captures what users need, why
it matters, and the acceptance criteria for a product capability.

## Supported markers and features

- **Frontmatter:** All required fields in the
  [Frontmatter catalog](../frontmatter.md) plus optional `depends_on`,
  `related_to`, and `supersedes`. (`device` is not allowed.)
- **Requirements:** Inline [`:rc:`](../markers.md#rc) declarations, structured
  [`:rt:Code`](../markers.md#rt) tables, and scoped
  [`:rcs:`](../markers.md#rcs) requirement sections.
- **Decisions:** Inline [`:dc:`](../markers.md#dc) declarations or
  [`:dt:Code`](../markers.md#dt) tables.
- **Concepts (optional):** An optional `## Concepts` section with sibling H3
  [`:td:`](../markers.md#td) declarations when the PRD owns new domain terms.
- **References:** [`:rr:`](../markers.md#rr), [`:dr:`](../markers.md#dr), and
  [`:tr:`](../markers.md#tr).

## Example

```markdown
---
id: EXPORT-PRD-001
type: prd
title: Order exports
version: 1.0.0
owner: product-team
updated_at: 2026-01-15
status: draft
depends_on:
  - EXPORT-BRD-001
---

# Order exports

## Concepts

### :td:acme.orders.export Order export

An Order export is a downloadable snapshot of a tenant's order history.

## Requirements

### :rcs:1.1 - Export format

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-1.1-001 | Tenant admins can download an :tr:acme.orders.export as CSV | Needed for audits and migrations | must | Output conforms to RFC 4180 | draft |
```

## Common CLI commands

```sh
m16t query documents --type prd --json
m16t requirements list docs/prds/001-order-exports.md --json
m16t requirements add docs/prds/001-order-exports.md \
  --type prd \
  --section-prefix 1.1 \
  --text "Include UTC timestamps in export rows" \
  --reasoning "Avoids timezone ambiguity across tenants" \
  --acceptance "Timestamps use ISO 8601 UTC"
```

See [Requirements and decisions](../requirements-and-decisions.md) and
[Terminology and concepts](../terminology.md) for detailed authoring rules.
