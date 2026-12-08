# TRD (`trd`)

A **Technical Requirements Document** (`type: trd`) describes the system
design, APIs, data models, and operational constraints that satisfy upstream
product or business requirements.

## Supported markers and features

- **Frontmatter:** All required fields in the
  [Frontmatter catalog](../frontmatter.md) plus optional `depends_on`,
  `related_to`, and `supersedes`. (`device` is not allowed.)
- **Requirements:** Inline [`:rc:`](../markers.md#rc) declarations, structured
  [`:rt:Code`](../markers.md#rt) tables, and scoped
  [`:rcs:`](../markers.md#rcs) requirement sections.
- **Decisions:** Inline [`:dc:`](../markers.md#dc) declarations or
  [`:dt:Code`](../markers.md#dt) tables.
- **References:** Link back to upstream requirements with
  [`:rr:`](../markers.md#rr), architecture decisions with
  [`:dr:`](../markers.md#dr), guideline rules with [`:rr:`](../markers.md#rr),
  and shared vocabulary with [`:tr:`](../markers.md#tr).

## Example

```markdown
---
id: EXPORT-TRD-001
type: trd
title: Asynchronous CSV export pipeline
version: 1.0.0
owner: platform-team
updated_at: 2026-01-18
status: in-review
depends_on:
  - EXPORT-PRD-001
---

# Asynchronous CSV export pipeline

This service implements :rr:EXPORT-PRD-001/REQ-1.1-001 and follows
:dr:EXPORT-ADR-001/D1.

## Technical requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| TECH-001 | Stream CSV rows directly to object storage | Prevents worker OOM on large tenants | must | Memory usage stays below 128 MB for 1M rows | draft |
```

## Common CLI commands

```sh
m16t query documents --type trd --json
m16t requirements list docs/trds/001-export-pipeline.md --json
m16t query graph EXPORT-TRD-001/TECH-001
```

See [Requirements and decisions](../requirements-and-decisions.md) for table
and section rules.
