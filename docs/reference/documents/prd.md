---
icon: lucide/clipboard-list
---

# PRD

A **Product Requirements Document** (`type: prd`) captures what users need, why
it matters, and the acceptance criteria for a product capability.

## Supported markers and features

- **Frontmatter:** All required fields in the
  [Frontmatter catalog](../frontmatter.md) plus optional `depends_on`,
  `related_to`, and `supersedes`. (`device` is not allowed.)
- **Requirements:** Inline [`:rc:`](../markers.md#rc) declarations, structured
  [`:rt:Code`](../markers.md#rt) tables, and scoped
  [`:rcs:`](../markers.md#rcs) requirement sections.
- **Decisions:** Inline [`:dc:`](../markers.md#dc) declarations or
  [`:dt:Code`](../markers.md#dt) tables.
- **Concepts (optional):** An optional `## Concepts` section with sibling H3
  [`:td:`](../markers.md#td) declarations when the PRD owns new domain terms.
- **References:** [`:rr:`](../markers.md#rr), [`:dr:`](../markers.md#dr), and
  [`:tr:`](../markers.md#tr).

## Example

```markdown title="examples/todo-app/specs/prds/001-platform-accounts-and-plans.md" linenums="1"
--8<-- "examples/todo-app/specs/prds/001-platform-accounts-and-plans.md"
```

## Common CLI commands

```sh
m16t query documents --type prd --json
m16t requirements list specs/prds/001-platform-accounts-and-plans.md --json
m16t requirements add specs/prds/001-platform-accounts-and-plans.md \
  --type prd \
  --section-prefix 1.2 \
  --text "Notify users before downgrading from Pro to Free with more than 3 lists" \
  --reasoning "Prevents unexpected read-only lockouts on existing lists" \
  --acceptance "Downgrade modal lists affected lists and archives extras safely"
```

See [How to define a requirement](../../how-to.md#how-to-define-a-requirement)
and [Markers](../markers.md) for detailed authoring rules.
