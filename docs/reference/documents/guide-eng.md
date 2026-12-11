---
icon: lucide/wrench
---

# Engineering guideline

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

```markdown title="examples/todo-app/specs/guidelines/api-testing.md" linenums="1"
--8<-- "examples/todo-app/specs/guidelines/api-testing.md"
```

## Common CLI commands

```sh
m16t query documents --type guide-eng --json
m16t rules --type guide-eng --json
m16t query document guide-api-001 --kind rule --json
```

See [How to write guideline rules](../../how-to.md#how-to-write-guideline-rules)
and the [CLI reference](../../tools/cli.md#m16t-rules) for section nesting,
device filtering, and rule allocation.
