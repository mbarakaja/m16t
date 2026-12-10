---
icon: lucide/book-open
---

# How-to

Practical guides showing the different ways to author specifications in m16t,
with links to the [Markers](reference/markers.md) and
[Frontmatter](reference/frontmatter.md) references for exact syntax and
validation rules.

## How to define a requirement

Any typed specification (`prd`, `brd`, `trd`, `adr`, or `amendment`) with valid
[`id`](reference/frontmatter.md#id) and [`type`](reference/frontmatter.md#type)
frontmatter can define requirements. Pick the Markdown structure that fits your
document—each one produces a tracked requirement you can reference with
[`:rr:`](reference/markers.md#rr).

!!! note "Guideline rules use `R001`, not `REQ-001`"
    In `guide-eng` and `guide-design` documents, [`:rc:`](reference/markers.md#rc)
    declares guideline rules (`R001`, `R002`, …) instead of requirements. See
    [Guidelines and rules](reference/guidelines.md).

### In a heading

Put [`:rc:<CODE>`](reference/markers.md#rc) at the start or end of a heading
when the requirement needs its own section of explanation below it:

```markdown title="examples/todo-app/specs/amendments/001-recurring-tasks.md" linenums="18"
--8<-- "examples/todo-app/specs/amendments/001-recurring-tasks.md:18:22"
```

### In a paragraph

Put [`:rc:<CODE>`](reference/markers.md#rc) inside a paragraph when a single
sentence states the requirement without needing its own heading:

```markdown title="examples/todo-app/specs/amendments/002-web-ux-enhancements.md" linenums="16"
--8<-- "examples/todo-app/specs/amendments/002-web-ux-enhancements.md:16:19"
```

### In a list item

Put [`:rc:<CODE>`](reference/markers.md#rc) on a bullet or numbered list item
when you want a compact checklist of requirements:

```markdown title="examples/todo-app/specs/amendments/002-web-ux-enhancements.md" linenums="21"
--8<-- "examples/todo-app/specs/amendments/002-web-ux-enhancements.md:21:24"
```

### In a table cell

Put [`:rc:<CODE>`](reference/markers.md#rc) in a cell of an ordinary Markdown
table when you don't need a full [requirements table](#in-a-requirements-table):

```markdown title="examples/todo-app/specs/amendments/002-web-ux-enhancements.md" linenums="26"
--8<-- "examples/todo-app/specs/amendments/002-web-ux-enhancements.md:26:31"
```

### In a requirements table

In a `prd`, `brd`, or `trd`, put [`:rt:Code`](reference/markers.md#rt) in the
first header cell of a table directly under `## Requirements`. Every plain code
in column 1 becomes a requirement declaration—no need to repeat `:rc:` on each
row:

```markdown title="examples/todo-app/specs/brds/001-freemium-todo-platform.md" linenums="16"
--8<-- "examples/todo-app/specs/brds/001-freemium-todo-platform.md:16:22"
```

Requires a non-empty `Reasoning` column on every row. See
[`:rt:` - Requirements Table](reference/markers.md#rt) for all table rules.

### In scoped requirement sections

When a `prd`, `brd`, or `trd` grows large, split `## Requirements` into numbered
[`:rcs:`](reference/markers.md#rcs) headings—each owning one
[`:rt:Code`](reference/markers.md#rt) table whose row codes inherit the section
prefix (`REQ-1.1-001`, `REQ-1.1-002`, …):

```markdown title="examples/todo-app/specs/prds/001-platform-accounts-and-plans.md" linenums="28"
--8<-- "examples/todo-app/specs/prds/001-platform-accounts-and-plans.md:28:42"
```

All `:rcs:` headings must use the same heading depth, codes must be consecutive
with no gaps starting at `001`, and scoped tables cannot be mixed with an
unscoped requirements table in the same document. See
[`:rcs:` - Requirement / Rule Code Section](reference/markers.md#rcs) for the
full rules.
