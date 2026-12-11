---
icon: lucide/briefcase
---

# BRD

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

```markdown title="examples/todo-app/specs/brds/001-freemium-todo-platform.md" linenums="1"
--8<-- "examples/todo-app/specs/brds/001-freemium-todo-platform.md"
```

## Common CLI commands

```sh
m16t query documents --type brd --json
m16t requirements list specs/brds/001-freemium-todo-platform.md --json
m16t query graph TODO-BRD-001/BUS-001 --direction downstream
```

See [How to define a requirement](../../how-to.md#how-to-define-a-requirement)
and [Markers](../markers.md) for table and section rules.
