# Engineering guideline (`guide-eng`)

An **Engineering Guideline** (`type: guide-eng`) defines reusable engineering
standards, coding conventions, and testing rules.

## Supported markers and features

- **Frontmatter:** All required fields in the
  [Frontmatter catalog](../frontmatter.md), optional relationship fields, and
  optional [`device`](../frontmatter.md#device) applicability (`web`, `phone`,
  `tablet`; omit for global applicability).
- **Rule declarations:** Explicit [`:rc:`](../markers.md#rc)`RNNN` codes
  (`R001`, `R002`, …, `R1000`), unique per page and never reused. Plain table
  codes do not substitute for explicit declarations.
- **Rule Code Sections:** Optional nested [`:rcs:`](../markers.md#rcs) headings
  (`## :rcs:1 - Title`, `### :rcs:1.1 - Subtitle`) with stable `#rcs-<code>`
  HTML anchors in Zensical.
- **References:** Local `:rr:R001` or cross-page `:rr:guide-py-001/R001`, plus
  [`:dr:`](../markers.md#dr) and [`:tr:`](../markers.md#tr).

## Example

```markdown
---
id: guide-py-001
type: guide-eng
title: Python testing guidelines
version: 1.0.0
owner: platform-team
updated_at: 2026-01-15
status: published
---

# Python testing guidelines

## :rcs:1 - Test documentation

Applies to automated test suites.

### :rcs:1.1 - Descriptions

#### :rc:R001 Describe test intent

Tests must describe the behavior they verify.
```

## Common CLI commands

```sh
m16t query documents --type guide-eng --json
m16t rules --type guide-eng --json
m16t query document guide-py-001 --kind rule --json
```

See [Guidelines and rules](../guidelines.md) for section nesting, device
filtering, and `m16t write rule` allocation.
