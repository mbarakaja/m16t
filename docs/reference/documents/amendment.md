# Amendment (`amendment`)

A **Specification Amendment** (`type: amendment`) records targeted additions,
modifications, or clarifications to an existing approved specification without
rewriting the original document in place.

## Supported markers and features

- **Frontmatter:** All required fields in the
  [Frontmatter catalog](../frontmatter.md) plus optional
  [`depends_on`](../frontmatter.md#depends_on),
  [`related_to`](../frontmatter.md#related_to), and
  [`supersedes`](../frontmatter.md#supersedes) to link the amendment to the
  documents it updates. (`device` is not allowed.)
- **Declarations:** Inline [`:rc:`](../markers.md#rc) requirements and
  [`:dc:`](../markers.md#dc) decisions.
- **References:** [`:rr:`](../markers.md#rr), [`:dr:`](../markers.md#dr), and
  [`:tr:`](../markers.md#tr).

## Example

```markdown
---
id: EXPORT-AMD-001
type: amendment
title: Add gzip compression for large exports
version: 1.0.0
owner: platform-team
updated_at: 2026-02-01
status: draft
depends_on:
  - EXPORT-PRD-001
related_to:
  - EXPORT-ADR-001
---

# Add gzip compression for large exports

## Compress exports over 10 MB :rc:REQ-001

Exports generated for :rr:EXPORT-PRD-001/REQ-1.1-001 that exceed 10 MB must be
delivered as `.csv.gz`, extending :dr:EXPORT-ADR-001/D1.
```

## Common CLI commands

```sh
m16t query documents --type amendment --json
m16t query graph EXPORT-AMD-001
```
