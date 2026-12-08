# Requirements and decisions

m16t uses inline markers to declare requirements and decisions and to reference
them across specifications. Because references target stable codes rather than
heading text or file paths, you can reword headings and reorganize files without
breaking traceability.

## Marker summary

| Marker | Meaning | Example |
| --- | --- | --- |
| `:rc:` | Requirement declaration | `## Export as CSV :rc:REQ-001` |
| `:dc:` | Decision declaration | `## Use RFC 4180 CSV :dc:D1` |
| `:rr:` | Requirement reference | `:rr:REQ-001` or `:rr:ORD-PRD-001/REQ-001` |
| `:dr:` | Decision reference | `:dr:D1` or `:dr:ORD-ADR-001/D1` |
| `:rt:Code` | Requirement table header | `\| :rt:Code \| Requirement \| ... \|` |
| `:dt:Code` | Decision table header | `\| :dt:Code \| Decision \| ... \|` |
| `:rcs:` | Requirement section heading | `### :rcs:7.1 - Export format` |

## Declaring requirements and decisions

Use `:rc:` for requirements and `:dc:` for decisions:

```markdown
# Authentication :rc:REQ-001

The product must support account recovery. :rc:REQ-002

The team will use an external identity provider. :dc:D1
```

### Code syntax

- **Requirement codes** use an alphabetic prefix, a hyphen, and one or more
  digits — for example `REQ-001`, `SEC-12`, or `BUS-7`.
- **Decision codes** use `D` followed by one or more digits — for example `D1`
  or `D42`.

Codes are matched case-insensitively and normalized to uppercase in the graph.

### Qualified identities

Declarations are scoped to their owning document. Their fully-qualified graph ID
combines the document ID and the code with a slash:

```text
ORD-PRD-001/REQ-001
ORD-PRD-001/D1
```

## Referencing requirements and decisions

References are always explicitly typed. Bare codes are never linked
automatically.

```markdown
This endpoint implements :rr:REQ-001 and follows :dr:D1.

It also depends on :rr:ORD-PRD-001/REQ-001 and :dr:ORD-ADR-001/D1.
```

- **Local references** omit the document prefix (`:rr:REQ-001`, `:dr:D1`) and
  resolve within the current document.
- **Cross-document references** include exactly one document ID and slash
  (`:rr:ORD-PRD-001/REQ-001`, `:dr:ORD-ADR-001/D1`).

References do not create declarations. m16t indexes all workspace documents
before resolving references, so a reference can appear before its declaration.
Unknown, malformed, type-mismatched, or ambiguous references produce validation
diagnostics.

## Requirement and decision tables

PRD, BRD, and TRD documents can declare requirements or decisions in structured
Markdown tables without repeating `:rc:` or `:dc:` on every row.

Place `:rt:Code` in the first header cell of a requirements table, or `:dt:Code`
in the first header cell of a decisions table. Plain codes in the first column
are then recognized as declarations:

```markdown
| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-001 | Tenant admins can export data | Needed for audits and migrations | should | Export is downloadable | draft |
```

Putting `:rt:` or `:dt:` in any cell other than the first header cell is a
validation error.

You can list and append validated rows from the CLI with
`m16t requirements list` and `m16t requirements add` (which allocates the next
requirement code automatically). See the [CLI reference](../tools/cli.md#m16t-requirements).

### Scoped requirement sections

Requirements tables in PRDs, BRDs, and TRDs can be organized into numbered
sections with `:rcs:<prefix> - <title>` headings:

```markdown
## Requirements

### :rcs:7.1 - Export format

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-7.1-001 | Support RFC 4180 CSV | Opens in standard spreadsheet tools | must | Valid CSV output | draft |
```

For PRD/BRD/TRD requirement sections:

- Scoped headings must share the same heading depth (for example, H3 groups
  under `## Requirements`).
- Each section owns one directly placed table without intervening subheadings.
- Scoped and unscoped requirement tables cannot be mixed in the same document.

## Supported placements

Declarations are recognized in four direct Markdown positions:

| Position | Requirement example | Decision example |
| --- | --- | --- |
| Heading | `## :rc:REQ-001 Export` | `### :dc:D1 Use CSV` |
| Paragraph | `Support CSV export. :rc:REQ-001` | `Use CSV. :dc:D1` |
| List item | `- Support CSV export. :rc:REQ-001` | `- Use CSV. :dc:D1` |
| Table cell | `\| :rc:REQ-001 \| ... \|` or `:rt:Code` table | `\| :dc:D1 \| ... \|` or `:dt:Code` table |

Rules for placement:

- A single Markdown element may contain at most one declaration.
- Indented container bodies (such as four-space-indented paragraphs inside
  admonitions, collapsible details, or loose lists) do **not** declare
  requirements or decisions.
- Typed references (`:rr:` and `:dr:`) *are* supported inside `!!!` admonitions
  and `???` / `???+` collapsible details, as well as headings, paragraphs, list
  items, and tables.

## Protected regions

Markers inside the following constructs remain literal text and are never parsed
as declarations or references:

- Fenced code blocks (` ``` `)
- Indented code blocks
- Inline code spans (`` `:rc:REQ-001` ``)
- HTML tags and HTML comments (`<!-- ... -->`)
- Blockquotes (`> ...`)
- Existing Markdown links (`[label](url)`)

Use inline code or fenced code blocks whenever you want to document m16t syntax
examples without creating phantom declarations.
