# Markers catalog

m16t adds inline markers and one block directive on top of standard Markdown.
Every marker has a fixed role, scope, and set of valid placements enforced by
`m16t-core`.

## Marker summary

| Marker | Role | Scope | Valid in | Example |
| --- | --- | --- | --- | --- |
| [`:rc:`](#rc) | Declares a requirement or rule | Document-local | Heading, paragraph, list item, table cell | `## Export CSV :rc:REQ-001` |
| [`:dc:`](#dc) | Declares a decision | Document-local | Heading, paragraph, list item, table cell | `## Use CSV :dc:D1` |
| [`:rr:`](#rr) | References a requirement or rule | Local or `DOC-ID/CODE` | Live prose, headings, lists, tables, admonitions | `:rr:EXPORT-PRD-001/REQ-001` |
| [`:dr:`](#dr) | References a decision | Local or `DOC-ID/CODE` | Live prose, headings, lists, tables, admonitions | `:dr:EXPORT-ADR-001/D1` |
| [`:rt:`](#rt) | Marks a requirements table | First header cell | Table header (`:rt:Code`) | `\| :rt:Code \| Requirement \|` |
| [`:dt:`](#dt) | Marks a decisions table | First header cell | Table header (`:dt:Code`) | `\| :dt:Code \| Decision \|` |
| [`:rcs:`](#rcs) | Declares a requirement or rule section | Document-local | Start of heading | `### :rcs:1.1 - Descriptions` |
| [`:td:`](#td) | Declares a global term | Global (3 segments) | Start of heading | `## :td:acme.orders.export Order export` |
| [`:tr:`](#tr) | References a global term | Global (3 segments) | Live prose, headings, lists, tables | `:tr:acme.orders.export` |
| [<code>::: speckit-terminology</code>](#speckit-terminology) | Renders a terminology index | Workspace-wide | Standalone block | <code>::: speckit-terminology</code> |

## Declarations

Declaration markers define a requirement, guideline rule, decision, or term in
place and assign it a stable code or ID. That identifier uniquely names the item
within its document (and, combined with the document ID or global namespace,
across the entire project) so other specifications, tools, and rendered docs can
reference it reliably even if headings or file paths change.

### `:rc:` - Requirement / Rule Code { #rc }

Think of `:rc:` as a **name tag** you stick on a requirement or a guideline
rule. Once it has a code, other documents can point to it by name—and even if
you rewrite the sentence or move the file later, every link still works.

#### Where you can put `:rc:`

You can place `:rc:<CODE>` in **four places** in Markdown: a **heading**, a
**paragraph**, a **list item**, or a **table cell**. Within that line, the
marker can go at the **start**, **middle**, or **end**:

=== "Heading"

    Put `:rc:<CODE>` at the **start** or **end** of a heading. Putting it at
    the start lines codes up cleanly in an outline; putting it at the end keeps
    the human-readable title first:

    ```markdown title="examples/todo-app/specs/amendments/001-recurring-tasks.md" linenums="18"
    --8<-- "examples/todo-app/specs/amendments/001-recurring-tasks.md:18:18"
    ```

    ```markdown title="examples/todo-app/specs/guidelines/api-testing.md" linenums="19"
    --8<-- "examples/todo-app/specs/guidelines/api-testing.md:19:22"
    ```

=== "Paragraph"

    Put `:rc:<CODE>` directly inside a paragraph when a single sentence states
    the requirement and doesn't need its own heading:

    ```markdown title="examples/todo-app/specs/amendments/002-web-ux-enhancements.md" linenums="18"
    --8<-- "examples/todo-app/specs/amendments/002-web-ux-enhancements.md:18:19"
    ```

=== "List item"

    Put `:rc:<CODE>` on any direct bullet or numbered list item when you want a
    compact checklist of requirements:

    ```markdown title="examples/todo-app/specs/amendments/002-web-ux-enhancements.md" linenums="23"
    --8<-- "examples/todo-app/specs/amendments/002-web-ux-enhancements.md:23:24"
    ```

=== "Table cell"

    Put `:rc:<CODE>` in a cell of a regular Markdown table. If your whole table
    lists requirements, use [`:rt:Code`](#rt) in the first header cell instead
    so you don't have to repeat `:rc:` on every row:

    ```markdown title="examples/todo-app/specs/amendments/002-web-ux-enhancements.md" linenums="28"
    --8<-- "examples/todo-app/specs/amendments/002-web-ux-enhancements.md:28:31"
    ```

Keep these rules in mind when placing `:rc:`:

- **Requires frontmatter:** `:rc:` only declares a requirement or rule inside a
  typed document with valid [`id`](frontmatter.md#id) and
  [`type`](frontmatter.md#type) frontmatter—it is ignored in ordinary Markdown
  files.
- **One declaration per element:** Put at most one declaration (`:rc:` or
  `:dc:`) in a single heading, paragraph, list item, or table cell.
- **Unique per document:** Every code must be unique across the entire
  document—you cannot reuse the same code even if it appears in a different
  section, table, or heading.
- **Examples stay safe:** `:rc:` inside backticks, code blocks, blockquotes,
  HTML, or Markdown links is ignored.
- **Have a whole list of requirements?** In PRDs, BRDs, and TRDs you don't need
  to repeat `:rc:` on every row—use [`:rt:` - Requirements Table](#rt) instead.

??? warning "Not supported inside admonitions or collapsible blocks"
    You **cannot** declare a requirement or guideline rule inside an admonition
    (`!!!`), a collapsible details block (`???` / `???+`), or a four-space-indented
    loose-list paragraph. The `:rc:` marker below is ignored and treated as plain
    text:

    ```markdown
    !!! note
        :rc:REQ-001 This is NOT declared as a requirement.
    ```

    If you want to mention an existing requirement or decision inside an
    admonition, use a **reference** ([`:rr:`](#rr) or [`:dr:`](#dr)) instead—those
    *are* supported inside admonitions.

#### Code formats

The code you write after `:rc:` depends on the document's
[`type`](frontmatter.md#type).

| Pattern | Description | Document `type` | Example |
| --- | --- | --- | --- |
| `<PREFIX>-<NNN>` | A short label (letters and digits only, starting with a letter—no spaces or underscores), a hyphen, and at least 3 digits. Case-insensitive (stored uppercase). | `prd`, `brd`, `trd`, `adr`, `amendment` | `REQ-001`, `BUS-001`, `TECH-001` |
| `REQ-<section>-<NNN>` | Scoped to a [`:rcs:`](#rcs) section. `<section>` must be a dotted section number (like `1.1` or `2.1.3`, not `1`) that **matches** the section prefix, starts at `001`, and increases with no gaps. | `prd`, `brd`, `trd` | `REQ-1.1-001`, `REQ-2.1-001` |
| `RNNN` | Uppercase `R` followed by **3 or more digits**, not all zeroes (`R000` and `r001` are rejected). Never prefixed by `:rcs:` section numbers. | `guide-eng`, `guide-design` | `R001`, `R002`, `R1000` |

In short: inside a `:rcs:2.1` section table, `REQ-1.1-001` is **not** allowed—every
row in section `2.1` must start with `REQ-2.1-` (beginning at `REQ-2.1-001`).
Outside a `:rcs:` table (for example, in an inline heading or paragraph),
`REQ-1.1-001` is accepted as a valid requirement code syntax.

??? tip "See also"
    - [`:rr:` - Requirement / Rule Reference](#rr) — reference a declared
      requirement or guideline rule from the same or another document.
    - [`:rt:` - Requirements Table](#rt) — declare requirements in a table
      without repeating `:rc:` on each row.
    - [Requirements and decisions](requirements-and-decisions.md) — tables,
      scoped sections, and cross-document references.
    - [Guidelines and rules](guidelines.md) — writing `guide-eng` and
      `guide-design` rules and allocating new `R001` codes.

### `:dc:` - Decision Code { #dc }

Declares a **decision**.

- **Code format:** `D` followed by one or more digits (`D1`, `D42`).
  Case-insensitive; normalized to uppercase.
- **Graph ID:** `<DOC-ID>/<CODE>`.
- **See also:** [Requirements and decisions](requirements-and-decisions.md).

### `:td:` - Term Declaration { #td }

Declares a **canonical global term** at the start of a heading (all six levels,
including Setext headings).

- **ID format:** Exactly three lowercase segments
  `<platform>.<domain>.<concept>`, each matching `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`.
- Requires a non-empty heading title (the preferred display term) and definition
  prose beneath it.
- Works in ordinary Markdown pages without frontmatter as well as PRD
  `## Concepts` sections.
- **See also:** [Terminology and concepts](terminology.md).

## References

Bare codes are never linked automatically. All references use explicit typed
markers.

### `:rr:` - Requirement / Rule Reference { #rr }

References a requirement or guideline rule declared with [`:rc:`](#rc) or
[`:rt:Code`](#rt).

- **Same document:** Use just the short code (`:rr:REQ-001` or `:rr:R001`).
- **Another document:** Combine the target document's [`id`](frontmatter.md#id)
  and the code with a slash (`<DOC-ID>/<CODE>`):

```markdown
The sync API implements :rr:PLAT-PRD-001/REQ-1.1-001. (1)
```

1. `PLAT-PRD-001` is the target document's frontmatter `id`, and `REQ-1.1-001` is the code declared inside that document.

That full `PLAT-PRD-001/REQ-1.1-001` name is also what you pass to
`m16t query graph` to trace everything connected to it.

- **Cross-document examples:** `:rr:PLAT-PRD-001/REQ-1.1-001` or `:rr:guide-api-001/R001`.
- **Supported placements:** Headings, paragraphs, list items, tables, `!!!`
  admonitions, and `???` / `???+` collapsible details.

### `:dr:` - Decision Reference { #dr }

References a decision.

- **Local:** `:dr:D1`
- **Cross-document:** `:dr:EXPORT-ADR-001/D1`
- Supported in headings, paragraphs, list items, tables, `!!!` admonitions, and
  `???` / `???+` collapsible details.

### `:tr:` - Term Reference { #tr }

References a canonical global term.

- Always uses the complete 3-segment lowercase ID, even on the declaring page
  (`:tr:acme.orders.export`).
- Trailing sentence punctuation stays outside the ID.
- Supported in paragraphs, list items, tables, and ordinary headings.

## Structural markers

Structural markers organize requirements, decisions, and guideline rules into
tables or grouped sections. They let you choose the layout that best fits each
document—from a compact table of requirements or decisions to numbered sections
that group related items—while keeping every declaration structured and
machine-checkable.

### `:rt:` - Requirements Table { #rt }

Placed as `:rt:Code` in the **first header cell** of a Markdown table to mark
plain codes in column 1 as requirement declarations. Placing `:rt:` in any
other cell is a validation error.

```markdown title="examples/todo-app/specs/brds/001-freemium-todo-platform.md" linenums="18"
--8<-- "examples/todo-app/specs/brds/001-freemium-todo-platform.md:18:22"
```

### `:dt:` - Decisions Table { #dt }

Placed as `:dt:Code` in the **first header cell** of a Markdown table to mark
plain codes in column 1 as decision declarations. Placing `:dt:` in any other
cell is a validation error.

```markdown title="examples/todo-app/specs/adrs/001-offline-storage.md" linenums="25"
--8<-- "examples/todo-app/specs/adrs/001-offline-storage.md:25:27"
```

### `:rcs:` - Requirement / Rule Code Section { #rcs }

Placed at the start of a heading as `:rcs:<prefix> - <title>` to group
requirements or guideline rules:

- **In PRDs, BRDs, and TRDs:** Scoped requirement sections must share the same
  heading depth, use unique prefixes within the document, and each own one
  directly placed `:rt:Code` table without intervening subheadings. Requirement
  codes in each table must match `REQ-<prefix>-NNN`, start at `001`, be
  **consecutive with no gaps**, and never repeat (`REQ-1.1-001`, `REQ-1.1-002`,
  …). Scoped and unscoped tables cannot be mixed.

```markdown title="examples/todo-app/specs/prds/001-platform-accounts-and-plans.md" linenums="28"
--8<-- "examples/todo-app/specs/prds/001-platform-accounts-and-plans.md:28:35"
```

- **In guidelines (`guide-eng`, `guide-design`):** Flexible nested Rule Code
  Sections without table requirements. Heading depth determines nesting; rule
  `RNNN` IDs stay independent of section codes. Zensical assigns stable
  `#rcs-<code>` anchors.

```markdown title="examples/todo-app/specs/guidelines/api-testing.md" linenums="13"
--8<-- "examples/todo-app/specs/guidelines/api-testing.md:13:26"
```

## Directives

### <code>::: speckit-terminology</code> - Terminology Index { #speckit-terminology }

Standalone block directive rendered by [`zensical_m16t`](../tools/zensical.md)
into an accessible, deterministically sorted table of active global terms,
canonical links, and definitions. Must occupy its own block; inline, code, and
blockquoted mentions do not expand.

## Placement and protected regions

- **One declaration per element:** A single heading, paragraph, list item, or
  table cell may contain at most one declaration.
- **No indented container declarations:** Four-space-indented bodies inside
  admonitions, collapsible details, or loose lists do not declare requirements
  or decisions.
- **Protected regions:** Markers inside fenced code blocks, indented code
  blocks, inline code spans, HTML tags/comments, blockquotes, and existing
  Markdown links always remain literal text.
