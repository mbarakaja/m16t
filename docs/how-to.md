---
icon: lucide/book-open
---

# How-to

Practical guides showing how to author specifications in m16t, with links to the
[Markers](reference/markers.md) and [Frontmatter](reference/frontmatter.md)
references for exact syntax and validation rules.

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

### Requirements as headers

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
its own code (`1.1`, `1.2`, …) and its own [`:rt:Code`](reference/markers.md#rt)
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
requirements (just avoid putting subheadings between a `:rcs:` heading and its
table).
