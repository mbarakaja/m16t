---
icon: lucide/cpu
---

# TRD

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

```markdown title="examples/todo-app/specs/trds/001-platform-sync-api.md" linenums="1"
--8<-- "examples/todo-app/specs/trds/001-platform-sync-api.md"
```

## Common CLI commands

```sh
m16t query documents --type trd --json
m16t requirements list specs/trds/001-platform-sync-api.md --json
m16t query graph PLAT-TRD-001/TECH-001
```

See [How to define a requirement](../../how-to.md#how-to-define-a-requirement)
and [Markers](../markers.md) for table and section rules.
