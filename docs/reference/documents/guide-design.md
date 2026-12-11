---
icon: lucide/palette
---

# Design guideline

A **Design Guideline** (`type: guide-design`) defines reusable UX, interaction,
and visual design standards—optionally scoped to specific device form factors.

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
- **References:** Local `:rr:R001` or cross-page `:rr:guide-ux-web-001/R001`,
  plus [`:dr:`](../markers.md#dr) and [`:tr:`](../markers.md#tr).

## Example

```markdown title="examples/todo-app/specs/guidelines/mobile-interactions.md" linenums="1"
--8<-- "examples/todo-app/specs/guidelines/mobile-interactions.md"
```

## Common CLI commands

```sh
m16t query documents --type guide-design --json
m16t rules --type guide-design --device phone --json
m16t query document guide-ux-mobile-001 --kind rule --json
```

`m16t rules --device phone` returns both `phone`-specific rules and global
rules (guidelines that omit `device`). See
[How to write guideline rules](../../how-to.md#how-to-write-guideline-rules)
for full details.
