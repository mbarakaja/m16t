---
icon: lucide/book-open
---

# How-to

Practical guides showing how to author specifications in m16t.

## How to create a spec file

Create a Markdown file anywhere in your workspace and add a YAML frontmatter
block at the top:

```markdown title="Basic spec file" linenums="1"
---
id: EXP-PRD-001 (1)
type: prd (2)
title: Order exports
version: 1.0.0
owner: product-team
updated_at: 2026-03-01
status: draft (3)
---

# Order exports

Allow workspace admins to download their order history as CSV.
```

1. **Document ID (`id`):** A unique identifier for this specification across the workspace, used when other documents reference it. See [`id`](reference/frontmatter.md#id).
2. **Document type (`type`):** Declares what kind of specification this file is (`prd`, `brd`, `trd`, `adr`, `amendment`, `guide-eng`, or `guide-design`). See [`type`](reference/frontmatter.md#type) and [Documents](reference/documents/index.md).
3. **Lifecycle status (`status`):** Tracks where the spec is in its lifecycle (`draft`, `review`, `approved`, `superseded`, `deprecated`, or `rejected`). See [`status`](reference/frontmatter.md#status) and the full [Frontmatter catalog](reference/frontmatter.md).

Setting [`id`](reference/frontmatter.md#id) and
[`type`](reference/frontmatter.md#type) is what makes the file visible to m16t
tools as a tracked specification—ordinary Markdown files without them are
treated as regular docs.

## How to define a requirement

Any typed specification (`prd`, `brd`, `trd`, `adr`, or `amendment`) with valid
[`id`](reference/frontmatter.md#id) and [`type`](reference/frontmatter.md#type)
frontmatter can define requirements. Pick one approach per document and stay
consistent—click the numbered annotations in each example to see the marker
rules.

### Requirements as headings

When a requirement needs its own explanation or context underneath it, make it
a heading. Put [`:rc:`](reference/markers.md#rc) at the start if you like codes
lined up in the outline, or at the end if you prefer reading the title first:

```markdown title="Heading" linenums="1"
## :rc:REQ-001 Export orders as CSV (1)

Users can download their order history as an RFC 4180 CSV file.

## Filter exports by date range :rc:REQ-002 (2)

Users can narrow an export to orders created within a start and end date.
```

1. **Heading (`:rc:` at start):** Place `:rc:<CODE>` at the start of a heading so codes line up cleanly in an outline. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).
2. **Heading (`:rc:` at end):** Place `:rc:<CODE>` at the end of a heading to keep the human-readable title first. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).

### Requirements per paragraph

When you're writing narrative prose and a single sentence states the
requirement, drop [`:rc:`](reference/markers.md#rc) right into the paragraph:

```markdown title="Paragraph" linenums="1"
:rc:REQ-001 Exports must support filtering by date range. (1)

Generated files must include :rc:REQ-002 a UTF-8 header row with column names. (2)

Completed export links must expire after 24 hours. :rc:REQ-003 (3)
```

1. **Paragraph (`:rc:` at start):** Place `:rc:<CODE>` at the start of a paragraph to make codes easy to scan down the left margin. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).
2. **Paragraph (`:rc:` in middle):** Place `:rc:<CODE>` inline in the middle of a sentence when tagging a specific clause. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).
3. **Paragraph (`:rc:` at end):** Place `:rc:<CODE>` at the end of a paragraph to keep the prose uninterrupted. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).

You can place `:rc:` anywhere in the paragraph—at the start, middle, or end—but
keep it to one requirement per paragraph so m16t knows which text belongs to
which code.

### List of requirements

When you want a quick, scannable checklist of requirements without extra prose
or columns, attach [`:rc:`](reference/markers.md#rc) directly to each bullet or
numbered item:

```markdown title="List item" linenums="1"
- :rc:REQ-001 Include column headers in every exported file. (1)
- :rc:REQ-002 Format timestamps in ISO 8601 UTC.
- Escape commas and quotes per RFC 4180. :rc:REQ-003 (2)
```

1. **List item (`:rc:` at start):** Place `:rc:<CODE>` at the start of a bullet or numbered list item to keep codes aligned down the left side. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).
2. **List item (`:rc:` at end):** `:rc:<CODE>` can also go at the end (or middle) of a line to keep the requirement text first. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).

### Requirements table

Tables are handy when you want structured columns—like reasoning, priority, or
status—next to each requirement. You have two ways to do it: tag each row
individually with [`:rc:`](reference/markers.md#rc) in a regular table, or mark
the first column header once with [`:rt:Code`](reference/markers.md#rt) so you
don't have to repeat the marker on every row.

```markdown title="Mark per cell" linenums="1"
| Code        | Rule                                          |
| ----------- | --------------------------------------------- |
| :rc:REQ-001 | Cap synchronous exports at 50,000 rows        | (1)
| :rc:REQ-002 | Return HTTP 429 when export rate limit is hit |
```

1. **Regular table cell (`:rc:`):** Place `:rc:<CODE>` in a cell of an ordinary Markdown table when you don't need a full requirements table. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).

```markdown title="Mark an entire column" linenums="1"
## Requirements

| :rt:Code | Requirement                                         | Reasoning                         | Priority | Status | (1)
| -------- | --------------------------------------------------- | --------------------------------- | -------- | ------ |
| REQ-001  | Log every export request with user ID and timestamp | Required for audit trails         | must     | draft  |
| REQ-002  | Mask customer tax IDs for non-admin roles           | Prevents unnecessary PII exposure | must     | draft  |
```

1. **Requirements table (`:rt:Code`):** Put `:rt:Code` in the first header cell of a table directly under `## Requirements` so every plain code in column 1 (`REQ-001`, `REQ-002`) is declared automatically without repeating `:rc:`. Requires a non-empty `Reasoning` column on every row (`prd`, `brd`, `trd` only). See [`:rt:` - Requirements Table](reference/markers.md#rt).

### Requirements per scope

Once a single page starts accumulating a lot of requirements, one long table
gets hard to scan. At that point, you can group related requirements into
numbered sections with [`:rcs:`](reference/markers.md#rcs)—each section gets
its own prefix (`1.1`, `1.2`, …) and its own [`:rt:Code`](reference/markers.md#rt)
table, and every requirement inside follows as a sub-requirement (`REQ-1.1-001`,
`REQ-1.2-001`, …) so related items stay grouped and distinct across the page.

```markdown title="Scoped requirement tables" linenums="1"
## :rcs:1.1 - Delivery and retention (1)

Large exports run asynchronously in the background and are delivered via a
temporary download link.

| :rt:Code    | Requirement                                     | Reasoning                          | Priority | Status | (2)
| ----------- | ----------------------------------------------- | ---------------------------------- | -------- | ------ |
| REQ-1.1-001 | Send a download link by email for async exports | Large exports exceed HTTP timeouts | must     | draft  |
| REQ-1.1-002 | Expire generated export files after 24 hours    | Limits exposure of customer data   | must     | draft  |

## :rcs:1.2 - Access and limits

Only admins can trigger exports, and concurrency caps keep the worker queue
healthy during peak hours.

| :rt:Code    | Requirement                                 | Reasoning                                   | Priority | Status |
| ----------- | ------------------------------------------- | ------------------------------------------- | -------- | ------ |
| REQ-1.2-001 | Restrict exports to workspace admin roles   | Prevents unauthorized access to order data  | must     | draft  |
| REQ-1.2-002 | Limit each user to 5 concurrent export jobs | Protects shared workers from queue overload | should   | draft  |
```

1. **Scoped section (`:rcs:`):** Group large `prd`, `brd`, or `trd` requirement lists under numbered `:rcs:<prefix> - <title>` headings at a uniform heading depth. See [`:rcs:` - Requirement / Rule Code Section](reference/markers.md#rcs).
2. **Scoped table (`:rt:Code`):** Each `:rcs:` section owns one `:rt:Code` table whose row codes (`REQ-1.1-001`, `REQ-1.1-002`) match the section prefix and increment consecutively from `001` with no gaps. See [`:rt:` - Requirements Table](reference/markers.md#rt).

You're free to add any explanatory paragraphs, notes, or other Markdown content
around your tables and between sections—it won't affect how m16t collects your
requirements (just avoid putting headings between a `:rcs:` heading and its
table).

## How to record a decision

Any typed specification (`adr`, `prd`, `brd`, `trd`, `amendment`, `guide-eng`,
or `guide-design`) can record technical or product decisions using `D<N>` codes
(`D1`, `D2`, …). Pick one approach per document and stay consistent—click the
numbered annotations in each example to see the marker rules.

### Decisions as headings

When a decision needs context, trade-offs, or consequences explained underneath
it, make it a heading. Put [`:dc:`](reference/markers.md#dc) at the start to
line up codes in the outline, or at the end if you prefer reading the title
first:

```markdown title="Heading" linenums="1"
## :dc:D1 Stream large exports to object storage (1)

Writing CSV rows directly to object storage keeps API memory usage flat even
for multi-gigabyte exports.

## Use RFC 4180 CSV formatting :dc:D2 (2)

Standard quoting and line endings let exported files open directly in Excel and
Google Sheets without a custom import step.
```

1. **Heading (`:dc:` at start):** Place `:dc:D<N>` at the start of a heading so decision codes line up cleanly in an outline. See [`:dc:` - Decision Code](reference/markers.md#dc).
2. **Heading (`:dc:` at end):** Place `:dc:D<N>` at the end of a heading to keep the human-readable title first. See [`:dc:` - Decision Code](reference/markers.md#dc).

### Decisions per paragraph

When a single sentence captures the choice inside narrative prose, drop
[`:dc:`](reference/markers.md#dc) right into the paragraph:

```markdown title="Paragraph" linenums="1"
:dc:D1 Background export jobs will run on a dedicated worker queue. (1)

Download links will use :dc:D2 pre-signed URLs scoped to the requesting user. (2)

Failed export jobs will retry up to three times with exponential backoff. :dc:D3 (3)
```

1. **Paragraph (`:dc:` at start):** Place `:dc:D<N>` at the start of a paragraph to make codes easy to scan down the left margin. See [`:dc:` - Decision Code](reference/markers.md#dc).
2. **Paragraph (`:dc:` in middle):** Place `:dc:D<N>` inline in the middle of a sentence when tagging a specific choice. See [`:dc:` - Decision Code](reference/markers.md#dc).
3. **Paragraph (`:dc:` at end):** Place `:dc:D<N>` at the end of a paragraph to keep the prose uninterrupted. See [`:dc:` - Decision Code](reference/markers.md#dc).

You can place `:dc:` anywhere in the paragraph—at the start, middle, or end—but
keep it to one decision per paragraph so m16t knows which text belongs to which
code.

### List of decisions

When you want a compact summary of decisions without separate sections, attach
[`:dc:`](reference/markers.md#dc) directly to each bullet or numbered item:

```markdown title="List item" linenums="1"
- :dc:D1 Encode all exported CSV files in UTF-8 without a BOM. (1)
- :dc:D2 Format currency amounts as decimal strings with two fractional digits.
- Compress exports larger than 10 MB with gzip. :dc:D3 (2)
```

1. **List item (`:dc:` at start):** Place `:dc:D<N>` at the start of a bullet or numbered list item to keep codes aligned down the left side. See [`:dc:` - Decision Code](reference/markers.md#dc).
2. **List item (`:dc:` at end):** `:dc:D<N>` can also go at the end (or middle) of a line to keep the decision text first. See [`:dc:` - Decision Code](reference/markers.md#dc).

### Decisions table

Tables work well when you want to list several decisions alongside their
rationale or trade-offs. You have two ways to do it: tag each row individually
with [`:dc:`](reference/markers.md#dc) in a regular table, or mark the first
column header once with [`:dt:Code`](reference/markers.md#dt) so you don't have
to repeat the marker on every row.

```markdown title="Mark per cell" linenums="1"
| Code   | Decision                                        |
| ------ | ----------------------------------------------- |
| :dc:D1 | Stream large exports directly to object storage | (1)
| :dc:D2 | Expire pre-signed download links after 24 hours |
```

1. **Regular table cell (`:dc:`):** Place `:dc:D<N>` in a cell of an ordinary Markdown table when you don't need a full decisions table. See [`:dc:` - Decision Code](reference/markers.md#dc).

```markdown title="Mark an entire column" linenums="1"
| :dt:Code | Decision                                        | Rationale                                 | (1)
| -------- | ----------------------------------------------- | ----------------------------------------- |
| D1       | Stream large exports directly to object storage | Keeps API memory flat for large datasets  |
| D2       | Expire pre-signed download links after 24 hours | Limits exposure of exported customer data |
```

1. **Decisions table (`:dt:Code`):** Put `:dt:Code` in the first header cell so every plain decision code in column 1 (`D1`, `D2`) is declared automatically without repeating `:dc:`. Unlike `:rt:Code`, a decisions table does not require a `Reasoning` column or a specific parent heading—use whatever columns fit your document. See [`:dt:` - Decisions Table](reference/markers.md#dt).

## How to write guideline rules

Engineering standards (`guide-eng`) and design standards (`guide-design`) use
[`:rc:`](reference/markers.md#rc) to declare reusable rules with `RNNN` codes
(`R001`, `R002`, …). Each guideline page owns its own sequence, and rule codes
stay stable over time—retire a rule rather than reusing its code.

### Creating a guideline file

Set [`type`](reference/frontmatter.md#type) to `guide-eng` or `guide-design` in
the frontmatter. If the guideline only applies to certain form factors, add an
optional [`device`](reference/frontmatter.md#device) list:

```markdown title="Guideline frontmatter" linenums="1"
---
id: UX-GUIDE-001
type: guide-design (1)
title: Touch and pointer interactions
version: 1.0.0
owner: design-systems
updated_at: 2026-03-01
status: approved
device: (2)
  - phone
  - tablet
---

# Touch and pointer interactions
```

1. **Guideline type (`type`):** Use `guide-eng` for engineering standards or `guide-design` for UX/design standards. See [`type`](reference/frontmatter.md#type).
2. **Device applicability (`device`):** Optional list of form factors (`web`, `phone`, `tablet`). Omit `device` altogether when a guideline applies to every device. Only valid on `guide-eng` and `guide-design` documents. See [`device`](reference/frontmatter.md#device).

### Defining rules

Declare each rule with [`:rc:RNNN`](reference/markers.md#rc)—uppercase `R`
followed by three or more digits (`R001`, `R002`, …, `R1000`). Just like
requirements, you can place `:rc:` in a heading, paragraph, or list item:

```markdown title="Rules" linenums="1"
## :rc:R001 Keep primary touch targets at least 44x44 pt (1)

Buttons and icons used on touch screens must provide a comfortable hit area
even when the visible icon is smaller.

:rc:R002 Never rely on hover states to reveal essential actions. (2)

- :rc:R003 Provide immediate visual feedback within 100 ms of a tap. (3)
```

1. **Rule as a heading (`:rc:`):** Best when a rule needs rationale, do/don't examples, or code snippets below it. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).
2. **Rule in a paragraph (`:rc:`):** Works when a single sentence states the rule clearly. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).
3. **Rule in a list item (`:rc:`):** Good for short, scannable checklists of rules. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).

In guidelines, plain table codes cannot replace explicit `:rc:R001`
declarations—always write `:rc:` on each rule.

### Grouping rules into sections

As a guideline grows, group related rules into numbered sections with
[`:rcs:`](reference/markers.md#rcs). Unlike scoped requirement tables in PRDs,
guideline sections don't require tables, can be nested freely using Markdown
heading levels, and don't change a rule's `R001` code if you move it later:

```markdown title="Rule sections" linenums="1"
## :rcs:1 - Touch targets (1)

Consistent target sizing reduces mis-taps on phones and tablets.

### :rc:R001 Keep primary touch targets at least 44x44 pt (2)

Apply padding around small icons so the interactive area meets the minimum.

### :rcs:1.1 - Compact toolbars (3)

Dense toolbars may reduce visual chrome, but hit areas still need separation.

#### :rc:R002 Maintain at least 8 pt spacing between adjacent actions

Prevents accidental activation of neighboring buttons in narrow headers.
```

1. **Top-level rule section (`:rcs:`):** Groups related prose and rules under a stable numeric label (`1`). See [`:rcs:` - Requirement / Rule Code Section](reference/markers.md#rcs).
2. **Independent rule code (`:rc:`):** Rule IDs stay `R001`, `R002`, … without the section prefix—reorganizing or moving a rule to another section never breaks existing `:rr:` references. See [`:rc:` - Requirement / Rule Code](reference/markers.md#rc).
3. **Nested rule section (`:rcs:`):** Markdown heading levels (`##`, `###`, `####`) determine nesting, and you can include context-only sections or prose freely alongside rules. See [`:rcs:` - Requirement / Rule Code Section](reference/markers.md#rcs).
