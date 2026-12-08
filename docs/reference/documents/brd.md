# BRD (`brd`)

A **Business Requirements Document** (`type: brd`) captures business goals,
commercial constraints, and high-level outcomes that downstream PRDs and TRDs
implement.

## Supported markers and features

- **Frontmatter:** All required fields in the
  [Frontmatter catalog](../frontmatter.md) plus optional `depends_on`,
  `related_to`, and `supersedes`. (`device` is not allowed.)
- **Requirements:** Inline [`:rc:`](../markers.md#rc) declarations, structured
  [`:rt:Code`](../markers.md#rt) tables, and scoped
  [`:rcs:`](../markers.md#rcs) requirement sections.
- **Decisions:** Inline [`:dc:`](../markers.md#dc) declarations or
  [`:dt:Code`](../markers.md#dt) tables.
- **References:** [`:rr:`](../markers.md#rr), [`:dr:`](../markers.md#dr), and
  [`:tr:`](../markers.md#tr).

## Example

```markdown
---
id: EXPORT-BRD-001
type: brd
title: Self-service audit exports
version: 1.0.0
owner: operations
updated_at: 2026-01-10
status: approved
---

# Self-service audit exports

## Requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| BUS-001 | Enterprise tenants can export order records without support tickets | Reduces support load during quarterly audits | must | Self-service export available in admin portal | approved |
```

## Common CLI commands

```sh
m16t query documents --type brd --json
m16t requirements list docs/brds/001-audit-exports.md --json
m16t query graph EXPORT-BRD-001/BUS-001 --direction downstream
```

See [Requirements and decisions](../requirements-and-decisions.md) for table
and section rules.
