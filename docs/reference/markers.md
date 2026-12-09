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

Think of `:dc:` as a **name tag for a decision**. Whenever your team settles on
a technical or product choice—like picking SQLite for offline storage—you stick
`:dc:D1` on it so specs, guidelines, and other decisions can point back to that
exact choice by name.

#### Where you can put `:dc:`

Like `:rc:`, you can place `:dc:<CODE>` in **four places** in Markdown: a
**heading**, a **paragraph**, a **list item**, or a **table cell** (at the
start, middle, or end of the line):

=== "Heading"

    Put `:dc:<CODE>` at the start or end of a heading to name a decision
    section:

    ```markdown title="examples/todo-app/specs/adrs/001-offline-storage.md" linenums="18"
    --8<-- "examples/todo-app/specs/adrs/001-offline-storage.md:18:18"
    ```

=== "Paragraph or list"

    Put `:dc:<CODE>` inside a sentence or bullet when a decision doesn't need
    its own heading:

    ```markdown
    Clients will store uncommitted edits in SQLite instead of IndexedDB. :dc:D1

    - :dc:D2 Resolve completion conflicts with last-write-wins timestamps.
    ```

=== "Table cell"

    Put `:dc:<CODE>` inside a regular table cell—or use
    [`:dt:Code`](#dt) in the first header cell so you don't repeat `:dc:` on
    every row:

    ```markdown title="examples/todo-app/specs/adrs/001-offline-storage.md" linenums="25"
    --8<-- "examples/todo-app/specs/adrs/001-offline-storage.md:25:27"
    ```

Keep these rules in mind when placing `:dc:`:

- **Requires frontmatter:** `:dc:` only declares a decision inside a typed
  document with valid [`id`](frontmatter.md#id) and
  [`type`](frontmatter.md#type) frontmatter.
- **One declaration per element:** Put at most one declaration (`:rc:` or
  `:dc:`) in a single heading, paragraph, list item, or table cell.
- **Unique per document:** Every decision code must be unique across the entire
  document—even across different sections or tables.
- **Examples stay safe:** `:dc:` inside backticks, code blocks, blockquotes,
  HTML, or Markdown links is ignored.

??? warning "Not supported inside admonitions or collapsible blocks"
    You **cannot** declare a decision inside an admonition (`!!!`), a
    collapsible details block (`???` / `???+`), or a four-space-indented
    loose-list paragraph. Use a **reference** ([`:dr:`](#dr)) to mention an
    existing decision inside an admonition instead.

#### Code format

| Pattern | Description | Document `type` | Example |
| --- | --- | --- | --- |
| `D<N>` | The letter `D` followed by one or more digits. Case-insensitive (stored uppercase). | `prd`, `brd`, `trd`, `adr`, `amendment`, `guide-eng`, `guide-design` | `D1`, `D2`, `D42` |

??? tip "See also"
    - [`:dr:` - Decision Reference](#dr) — link to a declared decision from the
      same or another document.
    - [`:dt:` - Decisions Table](#dt) — declare multiple decisions in a table
      without repeating `:dc:`.
    - [ADR (`adr`)](documents/adr.md) — full Architecture Decision Record
      example.

### `:td:` - Term Declaration { #td }

Think of `:td:` as a **glossary entry with a permanent global address**. You
define a shared domain term once—like *Account* or *Task list*—and any page in
the repository can link to it with [`:tr:`](#tr) without knowing which file it
lives in.

#### Where you can put `:td:`

Unlike `:rc:` and `:dc:`, a `:td:` marker can **only** go at the **start of a
heading** (any heading level H1–H6, including Setext headings). Everything
underneath that heading—including deeper subheadings—becomes the term's
definition until the next heading of the same or higher level.

=== "Ordinary Markdown page"

    Conceptual or glossary pages need **no frontmatter at all**:

    ```markdown title="examples/todo-app/specs/terminology.md" linenums="5"
    --8<-- "examples/todo-app/specs/terminology.md:5:12"
    ```

=== "Inside a PRD (`## Concepts`)"

    A PRD can declare terms it owns under an optional `## Concepts` heading
    using sibling H3 declarations:

    ```markdown title="examples/todo-app/specs/prds/001-platform-accounts-and-plans.md" linenums="21"
    --8<-- "examples/todo-app/specs/prds/001-platform-accounts-and-plans.md:21:26"
    ```

Keep these rules in mind when placing `:td:`:

- **No frontmatter required:** Works in ordinary Markdown pages as well as
  typed specifications.
- **Heading start only:** Placing `:td:` in a paragraph, list item, table cell,
  or mid-heading is a validation error.
- **Title and prose required:** The heading must have a human-readable display
  title after the ID (this becomes the preferred term), and the body must
  contain real prose—comments, whitespace, or code blocks alone don't count.
- **Sibling headings only:** Never nest one `:td:` heading inside another `:td:`
  definition, and never mix `:td:` with `:rc:`, `:dc:`, or `:tr:` on the same
  heading.
- **Unique across the whole workspace:** No two files (or headings in the same
  file) can declare the same term ID, even if their definitions are identical
  or one lives in an archived/terminal document.

#### Code format

| Pattern | Description | Document `type` | Example |
| --- | --- | --- | --- |
| `<platform>.<domain>.<concept>` | Exactly **three lowercase segments** separated by dots. Each segment starts with a lowercase letter and uses lowercase letters, digits, or internal hyphens only. No uppercase, underscores, slashes, or extra segments. | Any Markdown file | `todo.platform.account`, `todo.tasks.list` |

??? tip "See also"
    - [`:tr:` - Term Reference](#tr) — link to a declared term from any page.
    - [<code>::: speckit-terminology</code>](#speckit-terminology) — render an
      automatic terminology table in Zensical.
    - [Terminology and concepts](terminology.md) — naming, renaming, and CLI
      term queries.

## References

Reference markers point back to something declared elsewhere—a requirement, a
guideline rule, a decision, or a shared term. Bare codes are never linked
automatically, so every link is explicit, checked by `m16t validate`, and
turned into a clickable anchor by `zensical_m16t`.

### `:rr:` - Requirement / Rule Reference { #rr }

Think of `:rr:` as a **live link to a requirement or guideline rule** declared
with [`:rc:`](#rc) or [`:rt:Code`](#rt). Even if the target heading is
reworded or the file moves to another folder, `:rr:` keeps pointing to the
right place.

#### How to write `:rr:`

=== "Same document"

    Inside the same file, write just the short code:

    ```markdown
    This workflow satisfies :rr:REQ-1.1-001.
    ```

=== "Another document"

    Across files, combine the target document's [`id`](frontmatter.md#id) and
    the code with a slash (`<DOC-ID>/<CODE>`):

    ```markdown title="examples/todo-app/specs/trds/001-platform-sync-api.md" linenums="15"
    --8<-- "examples/todo-app/specs/trds/001-platform-sync-api.md:15:18"
    ```

=== "Inside an admonition"

    Unlike `:rc:` declarations, `:rr:` references **do** work inside `!!!`
    admonitions and `???` / `???+` collapsible blocks:

    ```markdown
    !!! note
        Quota enforcement implements :rr:PLAT-PRD-001/REQ-1.2-001.
    ```

Keep these rules in mind when using `:rr:`:

- **Where it works:** Headings, paragraphs, list items, tables, `!!!`
  admonitions, and `???` / `???+` collapsible details.
- **Punctuation is safe:** Trailing punctuation (like `.`, `,`, `;`, or `)`) is
  ignored automatically—`:rr:PLAT-PRD-001/REQ-1.1-001.` resolves cleanly.
- **Examples stay safe:** `:rr:` inside backticks, code blocks, blockquotes,
  HTML, or Markdown links stays literal text.
- **Full ID in CLI queries:** The cross-document `<DOC-ID>/<CODE>` form (such
  as `PLAT-PRD-001/REQ-1.1-001`) is also what you pass to `m16t query graph`.

#### Reference formats

| Pattern | Description | Example |
| --- | --- | --- |
| `:rr:<CODE>` | Links to a requirement or rule declared in the **same** document. | `:rr:REQ-001`, `:rr:R001` |
| `:rr:<DOC-ID>/<CODE>` | Links to a requirement or rule declared in **another** document. | `:rr:PLAT-PRD-001/REQ-1.1-001`, `:rr:guide-api-001/R001` |

??? tip "See also"
    - [`:rc:` - Requirement / Rule Code](#rc) — declare requirements and rules.
    - [CLI reference (`m16t query graph`)](../tools/cli.md#graph-traversal) —
      trace upstream and downstream links from a `<DOC-ID>/<CODE>` ID.

### `:dr:` - Decision Reference { #dr }

Think of `:dr:` as a **live link to a decision** declared with [`:dc:`](#dc) or
[`:dt:Code`](#dt). Use it whenever a spec or guideline explains *why* it
follows an earlier architectural or product choice.

#### How to write `:dr:`

=== "Same document"

    Inside the same file, write just the short decision code:

    ```markdown
    Conflict handling follows :dr:D2.
    ```

=== "Another document"

    Across files, combine the target document's [`id`](frontmatter.md#id) and
    the decision code with a slash (`<DOC-ID>/D<N>`):

    ```markdown title="examples/todo-app/specs/trds/003-mobile-sync-engine.md" linenums="17"
    --8<-- "examples/todo-app/specs/trds/003-mobile-sync-engine.md:17:20"
    ```

=== "Inside an admonition"

    Just like `:rr:`, `:dr:` references **do** work inside `!!!` admonitions
    and `???` / `???+` collapsible blocks:

    ```markdown
    !!! info
        Local persistence follows :dr:TODO-ADR-001/D1.
    ```

Keep these rules in mind when using `:dr:`:

- **Where it works:** Headings, paragraphs, list items, tables, `!!!`
  admonitions, and `???` / `???+` collapsible details.
- **Wrong-kind check:** Pointing `:dr:` at a requirement or term code is a
  validation error—only decision codes (`D1`, `D2`, …) are valid targets.
- **Examples stay safe:** `:dr:` inside backticks, code blocks, blockquotes,
  HTML, or Markdown links stays literal text.

#### Reference formats

| Pattern | Description | Example |
| --- | --- | --- |
| `:dr:D<N>` | Links to a decision declared in the **same** document. | `:dr:D1`, `:dr:D2` |
| `:dr:<DOC-ID>/D<N>` | Links to a decision declared in **another** document. | `:dr:TODO-ADR-001/D1` |

??? tip "See also"
    - [`:dc:` - Decision Code](#dc) — declare decisions inline.
    - [`:dt:` - Decisions Table](#dt) — declare decisions in a table.

### `:tr:` - Term Reference { #tr }

Think of `:tr:` as a **smart glossary link**. You write `:tr:<global-id>` in
your Markdown, and when published with `zensical_m16t`, readers see the
human-friendly preferred term (like **Task list**) as a clickable link back to
its definition—never a raw code.

#### How to write `:tr:`

Always write the **complete 3-segment lowercase ID**, even on the same page
where the term is declared:

=== "In prose"

    ```markdown title="examples/todo-app/specs/terminology.md" linenums="14"
    --8<-- "examples/todo-app/specs/terminology.md:14:17"
    ```

=== "In a requirements table"

    ```markdown title="examples/todo-app/specs/brds/001-freemium-todo-platform.md" linenums="18"
    --8<-- "examples/todo-app/specs/brds/001-freemium-todo-platform.md:18:22"
    ```

Keep these rules in mind when using `:tr:`:

- **Where it works:** Paragraphs, list items, tables, and ordinary headings—in
  both typed specs and ordinary Markdown pages (no frontmatter needed).
- **No shorthand or prefixes:** Never add a document ID before a term ID, and
  never shorten it—always write all three lowercase segments.
- **Strict casing:** Uppercase letters (`:tr:Todo.tasks.list`) are rejected,
  not normalized.
- **Punctuation is safe:** Trailing punctuation (like `.` or `,`) stays outside
  the ID.
- **Examples stay safe:** `:tr:` inside backticks, code blocks, blockquotes,
  HTML, or existing Markdown links stays literal text.

#### Reference format

| Pattern | Description | Example |
| --- | --- | --- |
| `:tr:<platform>.<domain>.<concept>` | Always the complete 3-segment lowercase global term ID, even on the declaring page. | `:tr:todo.platform.account`, `:tr:todo.tasks.list` |

??? tip "See also"
    - [`:td:` - Term Declaration](#td) — define a canonical global term.
    - [Terminology and concepts](terminology.md) — full terminology workflow
      and CLI queries.

## Structural markers

Structural markers organize requirements, decisions, and guideline rules into
tables or grouped sections. They let you choose the layout that best fits each
document—from a compact table of requirements or decisions to numbered sections
that group related items—while keeping every declaration structured and
machine-checkable.

### `:rt:` - Requirements Table { #rt }

Think of `:rt:Code` as a **shorthand switch for an entire table**. Instead of
repeating `:rc:` in front of every single row, you put `:rt:Code` once in the
top-left header cell and write plain requirement codes (`REQ-001`, `BUS-001`,
…) down the first column.

#### How to use `:rt:Code`

```markdown title="examples/todo-app/specs/brds/001-freemium-todo-platform.md" linenums="16"
--8<-- "examples/todo-app/specs/brds/001-freemium-todo-platform.md:16:22"
```

Keep these rules in mind when using `:rt:Code`:

- **Exact header cell:** Write literally `:rt:Code` in the **first column of
  the header row**. Putting `:rt:` in any other column or row is a validation
  error.
- **Required columns:** `m16t-core` requires column 1 (`:rt:Code`, with a valid
  non-empty code on every row) and a `Reasoning` column (case-insensitive
  header, non-empty on every row). Other columns (`Requirement`, `Priority`,
  `Acceptance criteria`, `Status`) are optional for validation—though
  `m16t requirements add` writes that 6-column layout by default.
- **Placement under a heading:** Place the table directly under `## Requirements`
  (for a single unscoped table) or directly under a [`:rcs:`](#rcs) heading
  (for scoped tables), with no intervening subheadings.
- **One mode per document:** Use either one unscoped requirements table or
  multiple `:rcs:`-scoped tables—do not mix both modes or put two unscoped
  tables in the same document.
- **Not for guidelines:** In `guide-eng` and `guide-design`, plain table codes
  cannot substitute for explicit `:rc:R001` declarations.

??? tip "See also"
    - [`:rcs:` - Requirement / Rule Code Section](#rcs) — split large
      requirement lists into numbered sections.
    - [CLI reference (`m16t requirements`)](../tools/cli.md#m16t-requirements) —
      list rows or append a validated row with automatic code allocation.

### `:dt:` - Decisions Table { #dt }

Think of `:dt:Code` as the **decision equivalent of `:rt:Code`**. Put
`:dt:Code` once in the top-left header cell of a table, and every plain
decision code (`D1`, `D2`, …) in the first column becomes a tracked decision
declaration.

#### How to use `:dt:Code`

```markdown title="examples/todo-app/specs/adrs/001-offline-storage.md" linenums="23"
--8<-- "examples/todo-app/specs/adrs/001-offline-storage.md:23:27"
```

Keep these rules in mind when using `:dt:Code`:

- **Exact header cell:** Write literally `:dt:Code` in the **first column of
  the header row**. Putting `:dt:` in any other column or row is a validation
  error.
- **Flexible columns:** Unlike `:rt:Code`, a decisions table does not require a
  `Reasoning` column or a `## Requirements` heading—choose whatever columns
  fit your ADR or spec (for example `Decision`, `Rationale`, `Status`).
- **Valid decision codes:** Every row in column 1 must use a valid decision
  code (`D1`, `D2`, …) unique across the document.

??? tip "See also"
    - [`:dc:` - Decision Code](#dc) — declare a single decision inline.
    - [`:dr:` - Decision Reference](#dr) — link to a declared decision.

### `:rcs:` - Requirement / Rule Code Section { #rcs }

Think of `:rcs:` as a **numbered folder inside a document**. You put
`:rcs:<prefix> - <title>` at the start of a heading to group related
requirements or guideline rules together.

How `:rcs:` behaves depends on the document's [`type`](frontmatter.md#type):

=== "Specifications (`prd`, `brd`, `trd`)"

    In PRDs, BRDs, and TRDs, `:rcs:` creates **scoped requirement sections**
    where every table row inherits the section's dotted prefix:

    ```markdown title="examples/todo-app/specs/prds/001-platform-accounts-and-plans.md" linenums="28"
    --8<-- "examples/todo-app/specs/prds/001-platform-accounts-and-plans.md:28:35"
    ```

    Rules for specification `:rcs:` sections:

    - **Uniform heading depth:** All `:rcs:` headings in the document must use
      the same heading level (for example H3 under `## Requirements`).
    - **Unique dotted prefixes:** Section prefixes (like `1.1`, `1.2`) must be
      unique within the document.
    - **One table per section:** Each section owns one directly placed
      `:rt:Code` table with no intervening subheadings.
    - **Matching, consecutive codes:** Every row code must match
      `REQ-<prefix>-NNN`, start at `001`, increase with **no gaps**, and never
      repeat (`REQ-1.1-001`, `REQ-1.1-002`, …).
    - **No mixing:** Scoped `:rcs:` tables and unscoped tables cannot be mixed
      in the same document.

=== "Guidelines (`guide-eng`, `guide-design`)"

    In guidelines, `:rcs:` creates **flexible nested Rule Code Sections** to
    organize prose and `RNNN` rules—with no table requirement:

    ```markdown title="examples/todo-app/specs/guidelines/api-testing.md" linenums="13"
    --8<-- "examples/todo-app/specs/guidelines/api-testing.md:13:26"
    ```

    Rules for guideline `:rcs:` sections:

    - **Nested by heading depth:** Markdown heading levels (`##`, `###`, …)
      determine nesting—not the numeric spelling. An ordinary heading closes
      any open section at equal or higher depth.
    - **Independent rule IDs:** Moving a rule between sections does **not**
      change its `R001` identity, and rule codes do not use the section prefix.
    - **Stable HTML anchors:** Zensical assigns `#rcs-<code>` anchors (such as
      `#rcs-1` and `#rcs-1.1`) that survive title edits. Link to them with
      standard Markdown links like `[Descriptions](api-testing.md#rcs-1.1)`.
    - **Incremental adoption:** Context-only sections (without rules) and
      unsectioned rules are both allowed.

??? tip "See also"
    - [Requirements and decisions](requirements-and-decisions.md) — scoped
      requirement tables in PRDs, BRDs, and TRDs.
    - [Guidelines and rules](guidelines.md) — nested Rule Code Sections and
      `m16t write rule` allocation.

## Directives

### <code>::: speckit-terminology</code> - Terminology Index { #speckit-terminology }

Think of `::: speckit-terminology` as an **automatic glossary page**. Drop it
into any authored Markdown page on its own line, and the
[`zensical_m16t`](../tools/zensical.md) renderer replaces it with a sorted,
accessible table of every active global term declared with [`:td:`](#td)
across your workspace—complete with links back to each canonical definition.

#### How to use <code>::: speckit-terminology</code>

```markdown
# Terminology

Shared concepts remain defined in their owning documents.

::: speckit-terminology
```

Keep these rules in mind:

- **Own block only:** The directive must sit on its own paragraph/block. Inline
  mentions, code blocks, and blockquotes do not expand.
- **No duplicate registry:** It projects definitions from your canonical
  `:td:` headings rather than copying them into a second source of truth.
- **Explicit empty state:** If no active `:td:` declarations exist in the
  workspace, it renders a clean empty state instead of failing.
- **Normal navigation:** Add the authored page to `nav` in `zensical.toml` like
  any other page—the renderer does not create virtual pages.

??? tip "See also"
    - [Terminology and concepts](terminology.md) — defining `:td:` terms and
      querying them from the CLI.
    - [Zensical renderer](../tools/zensical.md) — enabling `zensical_m16t` in
      `zensical.toml`.

## Placement and protected regions

- **One declaration per element:** A single heading, paragraph, list item, or
  table cell may contain at most one declaration.
- **No indented container declarations:** Four-space-indented bodies inside
  admonitions, collapsible details, or loose lists do not declare requirements
  or decisions.
- **Protected regions:** Markers inside fenced code blocks, indented code
  blocks, inline code spans, HTML tags/comments, blockquotes, and existing
  Markdown links always remain literal text.
