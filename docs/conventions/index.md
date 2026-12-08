# Conventions

m16t adds a small set of Markdown conventions on top of standard Markdown so
specifications stay readable as plain text while remaining machine-checkable.

## Overview

- **[Document types and metadata](documents.md):** Repository layout,
  workspace discovery via `m16t.toml`, required YAML frontmatter, document
  types (`prd`, `brd`, `trd`, `adr`, `amendment`, `guide-eng`, `guide-design`),
  lifecycle statuses, and document-level relationships.
- **[Requirements and decisions](requirements-and-decisions.md):** Inline
  `:rc:`/`:dc:` declarations, typed `:rr:`/`:dr:` references, traceability
  tables (`:rt:Code`, `:dt:Code`), scoped requirement sections (`:rcs:`),
  supported placements, and protected regions.
- **[Guidelines and rules](guidelines.md):** Engineering (`guide-eng`) and
  design (`guide-design`) rules with `:rc:RNNN` codes, `:rcs:` rule sections,
  optional `device` applicability, and safe rule collection and allocation.
- **[Terminology and concepts](terminology.md):** Global `:td:`/`:tr:`
  vocabulary with 3-segment lowercase IDs, ordinary Markdown declarations,
  optional PRD `## Concepts` sections, and generated terminology tables.

## Marker quick reference

| Marker | Role | Scope | Example |
| --- | --- | --- | --- |
| `:rc:` | Declare a requirement or guideline rule | Document-local | `## Export CSV :rc:REQ-001` or `### :rc:R001 ...` |
| `:dc:` | Declare a decision | Document-local | `## Use CSV :dc:D1` |
| `:rr:` | Reference a requirement or rule | Local or `DOC-ID/CODE` | `:rr:EXPORT-PRD-001/REQ-001` |
| `:dr:` | Reference a decision | Local or `DOC-ID/CODE` | `:dr:EXPORT-ADR-001/D1` |
| `:rt:Code` | Mark a requirements table | First header cell | `\| :rt:Code \| Requirement \| ... \|` |
| `:dt:Code` | Mark a decisions table | First header cell | `\| :dt:Code \| Decision \| ... \|` |
| `:rcs:` | Mark a requirement or rule section | Document-local | `### :rcs:1.1 - Descriptions` |
| `:td:` | Declare a global term | Global (3 segments) | `## :td:acme.orders.export Order export` |
| `:tr:` | Reference a global term | Global (3 segments) | `:tr:acme.orders.export` |
