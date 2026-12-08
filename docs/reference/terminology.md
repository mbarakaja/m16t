# Terminology and concepts

Terminology gives your repository a shared, canonical vocabulary with stable
global IDs. Unlike requirements and decisions, terms are not scoped to a
document ID and can be declared in ordinary Markdown pages without frontmatter.

## Declaring and referencing terms

Start a heading with [`:td:`](markers.md#td)`<global-id>` followed by the
preferred display term, then write the definition prose below it. Reference the
term anywhere with [`:tr:`](markers.md#tr)`<global-id>`:

```markdown
## :td:example.tenant.member Tenant member

A Tenant member is a User participating in a Tenant through an active membership.

### Explanation

This subsection remains part of the definition.

## Usage

An invitation allows a User to become a :tr:example.tenant.member.
```

### Declaration rules

- The `:td:` marker must appear at the start of a heading's content. All six
  heading levels (including Setext headings) are supported.
- The heading text after the ID supplies the preferred display term.
- A definition includes any deeper explanatory subsections and ends at the next
  heading of equal or higher level, or end of file.
- Every declaration requires both a non-empty title and definition prose
  (comments, whitespace, and code examples alone are not sufficient).
- Separate canonical terms must use sibling headings, never nested
  declarations.
- A term declaration heading cannot also declare a requirement/decision or
  contain a term reference.
- Placing `:td:` in a paragraph, list item, or table cell is a validation error.

## Global term IDs

Every term ID has exactly three lowercase segments:

```text
<platform>.<domain>.<concept>
```

Each segment must match `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`.

Rules for term IDs:

- Uppercase letters, underscores, slash-qualified IDs, numeric-only segments,
  and extra segments (fewer or more than three) are validation errors, not
  normalized inputs.
- Always reference the complete 3-segment ID, even on the declaring page.
- Trailing sentence punctuation stays outside the ID; malformed extended IDs do
  not prefix-resolve.
- Terms keep their identity even if you change the preferred label or move the
  definition to another file.
- To rename a term ID, update its declaration and all live references together
  (or use `m16t-lsp` rename). Obsolete IDs are not kept as aliases or redirects.
- Document synonyms or aliases in the definition prose rather than creating
  extra IDs.
- Duplicate term declarations within a file or across files are always errors,
  even when definitions are identical or one occurrence lives in an inactive
  document.

## Ordinary pages vs. PRD Concepts

You can define a term once in its owning conceptual Markdown page (no
frontmatter required) or in a PRD under an optional `## Concepts` section using
sibling H3 headings:

```markdown
## Concepts

### :td:example.tenant.member Tenant member

A Tenant member is a User participating through an active membership.
```

Omitting `## Concepts` or leaving it empty is valid. Reference concepts owned
elsewhere instead of redeclaring them.

## Protected regions and references

Term references (`:tr:`) work in paragraphs, lists, tables, and ordinary
headings. As with other m16t markers, occurrences in fenced/indented code,
inline code, HTML/comments, blockquotes, and existing Markdown links remain
literal text.

## Querying terms from the CLI

```sh
# List all active terms (sorted by preferred term, then ID)
m16t query terms --json

# Filter by owning platform or platform.domain
m16t query terms --owner example.tenant --json

# Filter by exact workspace-relative file path
m16t query terms --path docs/concepts/tenant.md --json

# Inspect one term and its usages
m16t query term example.tenant.member --json
m16t query graph example.tenant.member --json
```

In the traceability graph, term edges represent vocabulary usage rather than
requirement satisfaction or implementation.

## Rendering a terminology index in Zensical

With the [`zensical_m16t`](../tools/zensical.md) extension enabled:

- Term declarations render as human-readable headings with stable
  `#td--<global-id>` anchors (preserving dots and hyphens so
  `example.tenant.member-profile` and `example-tenant.member.profile` never
  collide).
- Term references render as plain-text links labeled with the preferred term,
  not monospace codes.
- You can add a generated terminology table to any authored page with the
  standalone `::: speckit-terminology` block:

```markdown
# Terminology

Shared concepts remain defined in their owning documents.

::: speckit-terminology
```

The directive renders a deterministically sorted table of preferred terms,
canonical links, and definitions (or an explicit empty state when no active
terms exist). Add the page to your site's normal `nav` configuration in
`zensical.toml`.
