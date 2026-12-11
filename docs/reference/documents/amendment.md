---
icon: lucide/file-diff
---

# Amendment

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

```markdown title="examples/todo-app/specs/amendments/001-recurring-tasks.md" linenums="1"
--8<-- "examples/todo-app/specs/amendments/001-recurring-tasks.md"
```

## Common CLI commands

```sh
m16t query documents --type amendment --json
m16t query graph TODO-AMD-001
```
