---
icon: lucide/tags
---

# Markers

m16t adds inline markers and one block directive on top of standard Markdown.
Every marker has a fixed role, scope, and set of valid placements enforced by
`m16t-core`.

## Markers catalog

| Marker | Role | Scope | Valid in | Example |
| --- | --- | --- | --- | --- |
| [`:rc:`](#rc) | Declares a requirement or rule | Document-local | Heading, paragraph, list item, table cell | `## Support weekly schedules :rc:REQ-001` |
| [`:dc:`](#dc) | Declares a decision | Document-local | Heading, paragraph, list item, table cell | `## Use SQLite for mutation queues :dc:D1` |
| [`:td:`](#td) | Declares a global term | Global (3 segments) | Start of heading | `## :td:todo.platform.account Account` |
| [`:rr:`](#rr) | References a requirement or rule | Local or `DOC-ID/CODE` | Live prose, headings, lists, tables, admonitions | `:rr:PLAT-PRD-001/REQ-1.1-001` |
| [`:dr:`](#dr) | References a decision | Local or `DOC-ID/CODE` | Live prose, headings, lists, tables, admonitions | `:dr:TODO-ADR-001/D1` |
| [`:tr:`](#tr) | References a global term | Global (3 segments) | Live prose, headings, lists, tables | `:tr:todo.platform.account` |
| [`:rt:`](#rt) | Marks a requirements table | First header cell | Table header (`:rt:Code`) | `\| :rt:Code \| Requirement \|` |
| [`:dt:`](#dt) | Marks a decisions table | First header cell | Table header (`:dt:Code`) | `\| :dt:Code \| Decision \|` |
| [`:rcs:`](#rcs) | Declares a requirement or rule section | Document-local | Start of heading | `### :rcs:1.1 - Accounts and authentication` |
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

Place `:rc:<CODE>` in **four places** in Markdown: a **heading**, a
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

`:rc:` follows the [shared declaration rules](#shared-rules) (requires typed
frontmatter, one declaration per element, unique across the entire document,
and ignored inside admonitions or protected regions). For whole requirement
tables in PRDs, BRDs, and TRDs, use [`:rt:` - Requirements Table](#rt)
instead.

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
    - [How to define a requirement](../how-to.md#how-to-define-a-requirement) —
      headings, paragraphs, lists, tables, and scoped sections.
    - [How to write guideline rules](../how-to.md#how-to-write-guideline-rules) —
      writing `guide-eng` and `guide-design` rules.

### `:dc:` - Decision Code { #dc }

Use `:dc:` to name a technical or product decision—like picking SQLite for
offline storage—so specs, guidelines, and other decisions can point back to
that exact choice with [`:dr:`](#dr).

#### Where you can put `:dc:`

`:dc:<CODE>` works in the same four positions as `:rc:` (**heading**,
**paragraph**, **list item**, or **table cell**), at the start, middle, or end
of the line:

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

    Put `:dc:<CODE>` in a cell of a regular Markdown table (or use
    [`:dt:Code`](#dt) in the first header cell so you don't repeat `:dc:` on
    every row):

    ```markdown
    | Code   | Decision                                                     |
    | ------ | ------------------------------------------------------------ |
    | :dc:D1 | Store uncommitted edits in an embedded SQLite mutation queue |
    ```

`:dc:` follows the same [shared declaration rules](#shared-rules) as `:rc:`
(requires typed frontmatter, one declaration per element, unique across the
document, and ignored inside admonitions or protected regions).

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

Think of `:td:` as a **glossary entry with a permanent global address**. Define
a shared domain term once—like *Account* or *Task list*—and any page in the
repository can link to it with [`:tr:`](#tr) without knowing which file it
lives in.

#### Where you can put `:td:`

Unlike `:rc:` and `:dc:`, `:td:` can **only** go at the **start of a heading**
(any level H1–H6, including Setext headings). Everything underneath that
heading—including deeper subheadings—becomes the term's definition until the
next heading of equal or higher level.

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

Rules specific to `:td:`:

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
    - [CLI reference (`m16t query terms`)](../tools/cli.md#querying-terminology) —
      listing and inspecting terms from the command line.

## References

Reference markers point back to something declared elsewhere—a requirement, a
guideline rule, a decision, or a shared term. Bare codes are never linked
automatically, so every link is explicit, checked by `m16t validate`, and
turned into a clickable anchor by `zensical_m16t`.

### `:rr:` - Requirement / Rule Reference { #rr }

Links to a requirement or guideline rule declared with [`:rc:`](#rc) or
[`:rt:Code`](#rt). Even if the target heading is reworded or the file moves to
another folder, `:rr:` keeps pointing to the right place.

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

- **Where it works:** Headings, paragraphs, list items, tables, `!!!`
  admonitions, and `???` / `???+` collapsible details.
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

Links to a decision declared with [`:dc:`](#dc) or [`:dt:Code`](#dt). Use it
whenever a spec or guideline explains *why* it follows an earlier architectural
or product choice.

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

    Just like `:rr:`, `:dr:` references work inside `!!!` admonitions and
    `???` / `???+` collapsible blocks:

    ```markdown
    !!! info
        Local persistence follows :dr:TODO-ADR-001/D1.
    ```

- **Where it works:** Headings, paragraphs, list items, tables, `!!!`
  admonitions, and `???` / `???+` collapsible details.
- **Decision targets only:** Pointing `:dr:` at a requirement or term code is a
  validation error—only decision codes (`D1`, `D2`, …) are valid targets.

#### Reference formats

| Pattern | Description | Example |
| --- | --- | --- |
| `:dr:D<N>` | Links to a decision declared in the **same** document. | `:dr:D1`, `:dr:D2` |
| `:dr:<DOC-ID>/D<N>` | Links to a decision declared in **another** document. | `:dr:TODO-ADR-001/D1` |

??? tip "See also"
    - [`:dc:` - Decision Code](#dc) — declare decisions inline.
    - [`:dt:` - Decisions Table](#dt) — declare decisions in a table.

### `:tr:` - Term Reference { #tr }

Links to a canonical global term declared with [`:td:`](#td). When published
with `zensical_m16t`, readers see the human-friendly preferred term (like
**Task list**) as a clickable link back to its definition—never a raw ID.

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

- **Where it works:** Paragraphs, list items, tables, and ordinary headings—in
  both typed specs and ordinary Markdown pages (no frontmatter needed).
- **No shorthand or prefixes:** Never add a document ID before a term ID, and
  never shorten it—always write all three lowercase segments.
- **Strict casing:** Uppercase letters (`:tr:Todo.tasks.list`) are rejected,
  not normalized.

#### Reference format

| Pattern | Description | Example |
| --- | --- | --- |
| `:tr:<platform>.<domain>.<concept>` | Always the complete 3-segment lowercase global term ID, even on the declaring page. | `:tr:todo.platform.account`, `:tr:todo.tasks.list` |

??? tip "See also"
    - [`:td:` - Term Declaration](#td) — define a canonical global term.
    - [CLI reference (`m16t query terms`)](../tools/cli.md#querying-terminology) —
      querying terms and usages from the command line.

## Structural markers

Structural markers organize requirements, decisions, and guideline rules into
tables or grouped sections. They let you choose the layout that best fits each
document—from a compact table of requirements or decisions to numbered sections
that group related items—while keeping every declaration structured and
machine-checkable.

### `:rt:` - Requirements Table { #rt }

Put `:rt:Code` once in the top-left header cell of a Markdown table so every
plain requirement code (`REQ-001`, `BUS-001`, …) down column 1 becomes a
tracked requirement declaration—no need to repeat `:rc:` on every row.

```markdown title="examples/todo-app/specs/brds/001-freemium-todo-platform.md" linenums="16"
--8<-- "examples/todo-app/specs/brds/001-freemium-todo-platform.md:16:22"
```

- **Exact header cell:** Write literally `:rt:Code` in the **first column of
  the header row**. Putting `:rt:` in any other column or row is a validation
  error.
- **Required columns:** `m16t-core` requires column 1 (`:rt:Code`, with a valid
  non-empty code on every row) and a `Reasoning` column (case-insensitive
  header, non-empty on every row). Other columns (`Requirement`, `Priority`,
  `Acceptance criteria`, `Status`) are optional for validation—though
  `m16t requirements add` writes that 6-column layout by default.
- **Heading ownership:** Place a single unscoped table directly under
  `## Requirements`, or split into multiple scoped tables under [`:rcs:`](#rcs)
  headings (with no intervening subheadings). Do not mix scoped and unscoped
  tables or put two unscoped tables in one document.
- **Not for guidelines:** In `guide-eng` and `guide-design`, plain table codes
  cannot substitute for explicit `:rc:R001` declarations.

??? tip "See also"
    - [`:rcs:` - Requirement / Rule Code Section](#rcs) — split large
      requirement lists into numbered sections.
    - [CLI reference (`m16t requirements`)](../tools/cli.md#m16t-requirements) —
      list rows or append a validated row with automatic code allocation.

### `:dt:` - Decisions Table { #dt }

Put `:dt:Code` once in the top-left header cell of a Markdown table so every
plain decision code (`D1`, `D2`, …) down column 1 becomes a tracked decision
declaration.

```markdown title="examples/todo-app/specs/adrs/001-offline-storage.md" linenums="23"
--8<-- "examples/todo-app/specs/adrs/001-offline-storage.md:23:27"
```

- **Exact header cell:** Write literally `:dt:Code` in the **first column of
  the header row**. Putting `:dt:` in any other column or row is a validation
  error.
- **Flexible columns:** Unlike `:rt:Code`, a decisions table does not require a
  `Reasoning` column or a `## Requirements` heading—choose whatever columns fit
  your ADR or spec (for example `Decision`, `Rationale`, `Status`).
- **Valid decision codes:** Every row in column 1 must use a valid decision
  code (`D1`, `D2`, …) unique across the document.

??? tip "See also"
    - [`:dc:` - Decision Code](#dc) — declare a single decision inline.
    - [`:dr:` - Decision Reference](#dr) — link to a declared decision.

### `:rcs:` - Requirement / Rule Code Section { #rcs }

Place `:rcs:<prefix> - <title>` at the start of a heading to group related
requirements or guideline rules into numbered sections. Its behavior depends on
the document's [`type`](frontmatter.md#type):

=== "Specifications (`prd`, `brd`, `trd`)"

    In PRDs, BRDs, and TRDs, `:rcs:` creates **scoped requirement sections**
    where every table row inherits the section's dotted prefix:

    ```markdown title="examples/todo-app/specs/prds/001-platform-accounts-and-plans.md" linenums="28"
    --8<-- "examples/todo-app/specs/prds/001-platform-accounts-and-plans.md:28:35"
    ```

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
    - [How to define a requirement](../how-to.md#requirements-per-scope) —
      scoped requirement tables in PRDs, BRDs, and TRDs.
    - [How to write guideline rules](../how-to.md#grouping-rules-into-sections) —
      nested Rule Code Sections in guidelines.

## Directives

### <code>::: speckit-terminology</code> - Terminology Index { #speckit-terminology }

Drop `::: speckit-terminology` onto its own line in any authored Markdown page,
and [`zensical_m16t`](../tools/zensical.md) replaces it with a sorted,
accessible table of every active global term declared with [`:td:`](#td)
across your workspace—complete with links back to each canonical definition.

```markdown
# Terminology

Shared concepts remain defined in their owning documents.

::: speckit-terminology
```

- **Own block only:** The directive must sit on its own paragraph/block. Inline
  mentions, code blocks, and blockquotes do not expand.
- **No duplicate registry:** Projects definitions from your canonical `:td:`
  headings rather than creating a second registry.
- **Explicit empty state:** If no active `:td:` declarations exist in the
  workspace, it renders a clean empty state instead of failing.
- **Normal navigation:** Add the authored page to `nav` in `zensical.toml` like
  any other page—the renderer does not create virtual pages.

??? tip "See also"
    - [`:td:` - Term Declaration](#td) — defining canonical global terms.
    - [CLI reference (`m16t query terms`)](../tools/cli.md#querying-terminology) —
      querying terms from the command line.
    - [Zensical renderer](../tools/zensical.md) — enabling `zensical_m16t` in
      `zensical.toml`.

## Shared rules { #shared-rules }

These rules apply across all markers unless noted otherwise above:

- **Frontmatter required for `:rc:` and `:dc:`:** Requirements, rules, and
  decisions are only declared inside typed documents with valid
  [`id`](frontmatter.md#id) and [`type`](frontmatter.md#type) frontmatter.
  Global terminology (`:td:` and `:tr:`) works in ordinary Markdown without
  frontmatter.
- **One declaration per element:** A single heading, paragraph, list item, or
  table cell may contain at most one declaration (`:rc:` or `:dc:`).
- **Unique per document:** Requirement, rule, and decision codes must be unique
  across the entire document—even across different sections, tables, or
  headings. Term IDs (`:td:`) must be unique across the entire workspace.
- **Trailing punctuation is safe:** Punctuation immediately after a reference
  (such as `.`, `,`, `;`, or `)`) is trimmed automatically.
- **Protected regions:** Markers inside fenced code blocks, indented code
  blocks, inline code spans, HTML tags or comments, blockquotes, and existing
  Markdown links always remain literal text.

??? warning "Declarations are not supported inside admonitions or collapsible blocks"
    You **cannot** declare a requirement, rule, or decision (`:rc:` / `:dc:`)
    inside an admonition (`!!!`), a collapsible details block (`???` /
    `???+`), or a four-space-indented loose-list paragraph. The marker below is
    ignored and treated as plain text:

    ```markdown
    !!! note
        :rc:REQ-001 This is NOT declared as a requirement.
    ```

    To mention an existing requirement or decision inside an admonition, use a
    **reference** ([`:rr:`](#rr) or [`:dr:`](#dr)) instead—those *are*
    supported inside admonitions.
