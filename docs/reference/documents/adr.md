---
icon: lucide/scale
---

# ADR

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

```markdown title="examples/todo-app/specs/adrs/001-offline-storage.md" linenums="1"
--8<-- "examples/todo-app/specs/adrs/001-offline-storage.md"
```

## Common CLI commands

```sh
m16t query documents --type adr --json
m16t query document TODO-ADR-001 --kind decision --json
m16t query graph TODO-ADR-001/D1
```

See [How to record a decision](../../how-to.md#how-to-record-a-decision) and
[Markers](../markers.md#dc) for decision code syntax and placement rules.
