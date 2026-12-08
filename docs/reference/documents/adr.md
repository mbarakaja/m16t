# ADR (`adr`)

An **Architecture Decision Record** (`type: adr`) captures a concrete technical
or architectural choice, the context behind it, and its consequences.

## Supported markers and features

- **Frontmatter:** All required fields in the
  [Frontmatter catalog](../frontmatter.md) plus optional `depends_on`,
  `related_to`, and `supersedes`. (`device` is not allowed.)
- **Decisions:** Inline [`:dc:`](../markers.md#dc) declarations (`D1`, `D2`, …)
  or structured [`:dt:Code`](../markers.md#dt) decision tables.
- **Requirements:** Inline [`:rc:`](../markers.md#rc) declarations when an ADR
  introduces constraints.
- **References:** [`:rr:`](../markers.md#rr), [`:dr:`](../markers.md#dr), and
  [`:tr:`](../markers.md#tr).

## Example

```markdown
---
id: EXPORT-ADR-001
type: adr
title: CSV export format
version: 1.0.0
owner: platform-team
updated_at: 2026-01-16
status: approved
depends_on:
  - EXPORT-PRD-001
---

# CSV export format

## Use RFC 4180 CSV :dc:D1

The export endpoint satisfies :rr:EXPORT-PRD-001/REQ-1.1-001 using RFC 4180 CSV
with UTF-8 encoding so files open directly in common spreadsheet applications.
```

## Common CLI commands

```sh
m16t query documents --type adr --json
m16t query document EXPORT-ADR-001 --kind decision --json
m16t query graph EXPORT-ADR-001/D1
```

See [Requirements and decisions](../requirements-and-decisions.md) for decision
code syntax and placement rules.
