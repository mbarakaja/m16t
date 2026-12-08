# Reference

m16t adds a small set of Markdown conventions on top of standard Markdown so
specifications stay readable as plain text while remaining machine-checkable.

## Catalogs

- **[Frontmatter catalog](frontmatter.md):** Complete reference for all
  required and optional frontmatter fields, lifecycle statuses, and validation
  rules.
- **[Markers catalog](markers.md):** Complete reference for every inline marker
  (`:rc:`, `:dc:`, `:rr:`, `:dr:`, `:rt:`, `:dt:`, `:rcs:`, `:td:`, `:tr:`),
  `::: speckit-terminology`, placements, and protected regions.

## Guides

- **[Documents](documents/index.md):** Supported document types (`prd`, `brd`, `trd`,
  `adr`, `amendment`, `guide-eng`, `guide-design`), ordinary Markdown pages,
  and workspace discovery via `m16t.toml`.
- **[Requirements and decisions](requirements-and-decisions.md):** Structuring
  requirements, decisions, traceability tables, and scoped sections.
- **[Guidelines and rules](guidelines.md):** Writing `guide-eng` and
  `guide-design` pages, nested rule sections, device applicability, and
  collecting or allocating rules.
- **[Terminology and concepts](terminology.md):** Defining canonical global
  terms, using PRD `## Concepts`, querying terms, and rendering a terminology
  index.
