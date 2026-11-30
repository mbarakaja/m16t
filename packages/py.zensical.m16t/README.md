# zensical-m16t

A Zensical / Python-Markdown extension that turns requirement and decision codes
and canonical terminology into reliable links. Authors mark each declaration
where it is defined and then reference it elsewhere. The extension uses the
shared Rust core to find declarations, give them stable anchors, and resolve
references back to them.

## What it does

The extension delegates declaration, reference, grammar, placement, and table
semantics to the `m16t-core` Rust engine through its Python binding. The
Zensical layer adapts the resulting definitions into an in-memory rendering
index and renders their HTML anchors and links. Core determines active-source
eligibility, including terminal specification statuses (`superseded`,
`deprecated`, or `rejected`).

When Zensical renders the site, typed references resolve against that index.
Requirement and decision references use the Rust Core `:rr:` and `:dr:`
semantics; bare codes are never linked automatically. Duplicate identities and
unresolved references are reported, and fail the build when `strict` is enabled.

Terminology adds `:td:` declarations and `:tr:` references to ordinary Markdown,
without requiring specification frontmatter. Its global IDs never acquire a
document-ID prefix.

This removes the need to maintain hand-written anchor links when a page moves or
a document is reorganized. The Rust core remains independent of HTML and
Zensical.

## Author syntax

Definitions are explicit; references use typed markers.

!!! note "Example codes"

    Codes containing `EXAMPLE` in this README are fictional and used only to
    demonstrate the syntax. `EXAMPLE-REQ-NNN` is a descriptive placeholder, not
    a valid code. The examples use `FR-EXAMPLE-CAPABILITY-001`, which follows a
    real spec-index grammar but does not identify a repository requirement.

### Defining codes

Prefix a requirement code with `:rc:` where the requirement is defined:

```markdown
:rc:FR-EXAMPLE-CAPABILITY-001
```

The code after `:rc:` must match one of the requirement-ID formats recognized by
spec-index: CTIA (`CTIA-8.1-006`), Safety Stack (`L1-01`), regulatory compliance
(`RC-21`), house functional requirements (`FR-TRACK-NAV-001`), Horizon inline
requirements (`BR-D-1.1` or `FR-V-2.3`), or Horizon PRS requirements
(`HORI-PRS-2001`). A marker such as `:rc:EXAMPLE-REQ-NNN` does not match that
grammar and remains ordinary text.

Prefix a decision number with `:dc:` where the decision is defined:

```markdown
:dc:D1
```

Decision codes must use `D` followed by an integer (`D1`, `D2`, and so on).
Decision definitions are recognized according to Core's specification rules.
Other document types—and markers such as `:dc:DECISION-1`—remain ordinary text.

The marker is removed from the displayed text: readers see
`FR-EXAMPLE-CAPABILITY-001` or `D1`, and that text becomes the anchor. See
[Supported placement](#supported-placement) for where a definition can be
written.

Requirement and decision identities are both document-qualified by Rust Core.
For example, `:rc:FR-EXAMPLE-CAPABILITY-001` in `EXAMPLE-PRD-001` has the
identity `EXAMPLE-PRD-001/FR-EXAMPLE-CAPABILITY-001`, while `:dc:D1` in
`EXAMPLE-ADR-001` has the identity `EXAMPLE-ADR-001/D1`. HTML anchors replace
the identity slash with `--`, for example
`rc--EXAMPLE-PRD-001--FR-EXAMPLE-CAPABILITY-001`.

### Guideline rules

`guide-eng` and `guide-design` pages support explicit Rule Codes:

```markdown
### :rc:R001 Separate activation from selection

Opening a record must not change selection.
```

Each page owns an independent `R001`, `R002`, … sequence. References use
`:rr:R001` locally and `:rr:guide-ux-web-001/R001` across pages. The native
Core determines code validity and owning type; PRD requirement grammar is not
changed. Rule anchors include an accessible **Rule Code** label. Protected code
examples never declare rules.

Guidelines render the existing ID/status/version metadata plus explicit type
and device applicability. Omitted `device` displays **Global**; supported device
arrays contain `web`, `phone`, or `tablet`. Guideline validation errors fail
strict builds, including errors on other discovered guideline pages. Non-strict
builds report errors and do not anchor rules from invalid guideline documents.

Guideline Rule Code Sections use `## :rcs:1 - Title`, with optional nested
coded headings such as `### :rcs:1.1 - Subtitle`. They group rule headings and
prose without requiring tables or changing `RNNN` identities. The native Core
owns nesting, uniqueness, source ranges, and section membership.

Guideline section headings receive stable `rcs-<code>` IDs: `#rcs-1.1` and
`#rcs-11` remain distinct and survive title changes. Their badges expose
**Rule Code Section** accessible labels, and TOC/permalink links target the same
ID. Normal Markdown links can target these fragments. Custom IDs must match the
canonical ID; strict builds reject conflicts or collisions instead of silently
breaking links. Section prefixes share the terminology source-range projection
pass; only Core-approved markers are rendered, so escaped headings and protected
examples cannot acquire an existing section's identity. Existing PRD section
formatting and title-derived fragments are unchanged.

Search tags use Zensical's own frontmatter support: for example `tags: [UX]`
for a UX guideline. The extension does not silently rewrite source tags or
impose project-specific ID conventions. Navigation-only pages need no type or ID.

### Referencing codes

Reference a requirement with the explicit `:rr:` marker. A reference in the
current document may use the short code; cross-document references use the
qualified `DOC-ID/CODE` form:

```markdown
The service implements :rr:FR-EXAMPLE-CAPABILITY-001.
The service implements :rr:EXAMPLE-PRD-001/FR-EXAMPLE-CAPABILITY-001.
```

Reference a decision with the explicit `:dr:` marker. Cross-document references
use `DOC-ID/D<n>`:

```markdown
This follows :dr:EXAMPLE-ADR-001/D1.
```

Typed requirement and decision references also link inside ordinary `!!!`
admonitions and collapsible `???` / `???+` details, including nested bodies,
list items, and tables. Code examples and other protected content stay literal.
This does not make indented requirement or decision declarations eligible.

Bare requirement and decision codes are never linked automatically. Typed
references link only when Rust Core recognizes and resolves them. Unresolved,
malformed, ambiguous, and type-mismatched references remain text and fail the
build under `strict` mode.

### Defining and referencing terminology

Place `:td:<global-id>` at the start of a heading's content:

```markdown
## :td:example.tenant.member Tenant **member**

A Tenant member participates in a Tenant through an active membership.

### Context

This explanatory subsection remains part of the definition.

## :td:example.tenant.owner Tenant owner

A Tenant owner administers the Tenant.
```

All six heading levels are supported. A definition ends at the next heading of
equal or higher level, or EOF. A declaration requires a non-empty display title
and definition prose. Deeper explanatory subsections are allowed, but nested
term declarations are errors.

The preferred display term comes from the heading as plain text. Authored
heading formatting is retained when rendering the canonical heading:

```html
<h2 id="td--example.tenant.member">Tenant <strong>member</strong></h2>
```

Use the complete ID for every reference, including same-page references:

```markdown
An invitation allows a User to become a :tr:example.tenant.member.
```

Readers see a plain text link labeled **Tenant member**, not a monospace ID.
References work in paragraphs, list items, table cells, and ordinary headings.
Heading labels are resolved before TOC, permalink, and generated slug capture.

IDs have exactly three lowercase segments:

```text
<platform>.<domain>.<concept-key>
```

Each segment follows `[a-z][a-z0-9]*(?:-[a-z0-9]+)*`. There is no local shorthand,
case normalization, document prefix, automatic bare-word linking, or custom
reference-label syntax. A malformed extended ID never resolves to a valid
shorter prefix. Document aliases as prose in the canonical definition; aliases
do not create another ID.

Ordinary conceptual pages need no frontmatter. PRDs may also define canonical
terms under an optional `## Concepts` container, using sibling H3 declarations.
A PRD should reference an existing canonical term rather than redeclare it.

Canonical fragments are `td--<global-id>`, preserving dots and hyphens exactly.
For example, `example.tenant.member-profile` and
`example-tenant.member.profile` have different fragments. A custom heading ID must
equal the canonical fragment; a conflicting ID is an error. No legacy fragment
aliases are emitted.

### Generated terminology entry point

Author a normal Markdown page and add this standalone block:

```markdown
# Terminology

Shared concepts retain their definitions in their owning modules.

::: speckit-terminology
```

The directive renders an accessible two-column table of preferred terms and
their full canonical definitions. Rows sort by preferred term, then ID. Each
term links to its canonical declaration; the definition is projected from that
same declaration rather than creating another declaration registry.

With no valid active declarations, it displays an explicit empty state.
Ambiguous and non-renderable declarations are never presented as canonical
links. Add the authored page to the host's normal navigation configuration;
the extension does not create a virtual page or a site-wide plugin hook.

The directive must occupy its own block. Inline mentions, code examples, and
blockquoted examples do not expand.

## Supported placement

The extension follows spec-index's source-level placement rules. Both recognize
explicit `:rc:` definition markers in the same four Markdown positions, and
recognize `:dc:` according to Core's document rules:

| Position | Requirement definition | Decision definition |
|---|---|---|
| Table cell | `\| :rc:FR-EXAMPLE-CAPABILITY-001 \|` | `\| :dc:D1 \|` |
| Paragraph | `Requirement: :rc:FR-EXAMPLE-CAPABILITY-001` | `Decision: :dc:D1` |
| List item | `- :rc:FR-EXAMPLE-CAPABILITY-001` | `- :dc:D1` |
| Heading | `## :rc:FR-EXAMPLE-CAPABILITY-001` | `### :dc:D1` |

Valid m16t traceability tables can also declare plain codes. A requirements
table uses `:rt:Code` in its first header cell and a decisions table uses
`:dt:Code`; the first-column codes receive the same anchors as explicit markers.

These positions are determined from the Markdown source, just as spec-index
determines them. A marker on a direct paragraph, list-item, heading, or table
line is eligible. Rendering some other source form as an HTML paragraph or list
does not make it eligible. For example, a four-space-indented paragraph inside
an admonition or a loose list is ignored even though Python-Markdown eventually
renders it as a `<p>` element.

These are positions, not alternative marker syntaxes. Explicit definitions use
`:rc:` or `:dc:`. A decision definition in a heading uses the explicit marker,
for example `### :dc:D1`. Plain headings such as `### D1` are ordinary headings.
Indented or blockquoted markers are not definitions.

A code placed anywhere else is not a definition. It is ignored by the definition
index and treated as ordinary text. The same is true for a marker in a terminal
document.

Term declarations have their own Core-owned placement rule: the start of a
heading's content. A declaration in live prose, a list, or a table is an error,
not another term-declaration syntax.

### Invalid placements and syntax examples

A marker creates a definition only when its code has valid Core grammar and it
appears in a supported live Markdown position. To show valid syntax as an
example, put it in an inline code span, a fenced or indented code block, or an
HTML comment. The indexer ignores these protected examples, so they never become
phantom definitions or false duplicates.

Container syntax does not broaden supported positions. A marker on the source
line of a direct list item is supported for requirements/decisions, but markers
inside blockquotes or four-space-indented container content—such as an
admonition body, details body, or loose-list paragraph—are ignored.

For example, this direct list-item definition is recognized:

```markdown
- :rc:FR-EXAMPLE-CAPABILITY-001
```

This indented admonition paragraph is not:

```markdown
!!! note
    :rc:FR-EXAMPLE-CAPABILITY-001
```

Example — in the PRD requirements table:

```markdown
| :rc:FR-EXAMPLE-CAPABILITY-001 | The example capability shall run as a standalone service… |
```

…and in a TRD that implements it:

```markdown
This service satisfies :rr:FR-EXAMPLE-CAPABILITY-001 by running its own compute and storage.
```

Core also protects term markers in code, HTML/comments, blockquotes, and existing
Markdown links. The renderer does not rewrite an existing link or create nested
links.

## How it works

Zensical renders each page independently and builds incrementally, so a
reference cannot be resolved from page-render order alone. The extension asks
Rust Core to build the semantic workspace index before rendering references.

**1. Build the index (once, from the host content root).**
On its first use in the build process, the extension passes the host-provided
content root to `m16t-core`. Core parses every discovered Markdown document,
applies the optional workspace configuration, and returns deterministic
declarations, references, qualified identities, diagnostics, and duplicate
information. Python retains that snapshot and adapts valid declarations into
rendered page targets.

The process-global cache includes content/configuration roots, enabled
requirement/decision types, and strictness. Markdown edits, additions, deletions,
and `m16t.toml` modification invalidate the snapshot.

The compatibility scanners for existing requirement/decision presentation
remain in place. Terminology does not add a second Python marker parser:
Core-approved UTF-8 source ranges are projected onto the current Markdown input
and replaced with opaque per-conversion tokens.

**2. Render definitions (local).**
Requirement and decision markers become inline-code anchors:

```html
<code class="ref-code ref-code--rc" id="rc--EXAMPLE-PRD-001--FR-EXAMPLE-CAPABILITY-001">FR-EXAMPLE-CAPABILITY-001</code>
```

Term declarations instead remain human-readable headings, with stable
`td--<global-id>` IDs and their authored inline formatting.

**3. Link typed references.**
Requirement/decision citations retain their inline-code presentation.
Terminology citations display the Core preferred term as a plain text link.

Every generated link uses the existing **source-relative `.md#anchor`**
adapter. Zensical's own link rewriter determines directory URLs and deployment
paths. The extension does not construct final directory URLs or site prefixes.
A Core-resolved term is not renderable if its canonical source is missing,
outside the content root, or unsupported by that adapter.

The current page's source path comes from the rendering context attached to the
active Markdown instance, not a version-specific global autorefs store. This
prevents standalone or nested renders from borrowing another page's source.

**Registration order.** Requirement/decision definitions register at priority
175, above emoji and below inline code. Their placement processor runs before
citation linking at 10. Terminology source projection runs after whitespace
normalization and before fenced/HTML preprocessing; only opaque approved
tokens enter inline processing. Canonical term headings finalize at 7, after
explicit attributes at 8. General presentation runs at 6, before TOC capture at
5. Navigation labels, generated heading IDs, and permalinks therefore agree.

### Module layout

| Module | Responsibility |
|---|---|
| `sigil.py` | compatibility marker grammar and stable HTML anchor formatting |
| `frontmatter.py` | source metadata and compatibility placement support |
| `placement.py` | compatibility source-line placement rules |
| `scan.py` | compatibility structural scanner |
| `native.py` | checked Rust JSON boundary and native validators |
| `index.py` | adapts Core snapshots, preserves diagnostics, rejects non-renderable term targets |
| `runtime.py` | option-aware global semantic cache and current-page lookup |
| `processor.py` | document metadata and requirement/decision definition presentation |
| `citation.py` | Core-backed requirement/decision citations |
| `terminology.py` | approved term occurrence presentation, canonical headings, discovery directive |
| `presentation.py` | section prefixes, table badges, heading IDs, theme CSS |
| `extension.py` | host roots, options, and processor registration |
| `urls.py` | source-relative `reference_href()` adapter |

## Rendered marker presentation

Markers remain unchanged in Markdown source and in Core's semantic input.
Only generated HTML and derived navigation labels are formatted:

```markdown
### :rcs:3.1 The Title
```

```html
<h3 id="rcs-31-the-title"><code class="ref-code ref-code--rcs">3.1</code> The Title</h3>
```

All six heading levels support this display form and the existing
`:rcs:3.1 - The Title` form. The numeric prefix is code; the title and its
authored links/emphasis remain outside it. Display support does not change
Core's requirement-section grammar: `:rcs:<prefix> - <title>` is required at
heading start. For PRD/BRD/TRD requirement sections, scoped headings must use the same depth; the
PRD default is H3 groups under H2 Requirements. Each group owns one directly
placed table, without intervening subheadings; scoped and unscoped tables cannot
be mixed.

Exact first table-header markers become uppercase kind badges:

```html
<!-- :rt:Code -->
<th><code class="ref-code ref-code--rt">R</code> Code</th>
<!-- :dt:Code -->
<th><code class="ref-code ref-code--dt">D</code> Code</th>
```

Requirement badges use the theme's primary hue; decision badges use its accent.
Both blend with the theme's code foreground for contrast over the code
background in light and dark schemes. Browsers without `color-mix()` inherit
the readable code foreground. `css = false` disables injected styling, not
the HTML formatting.

Inline code, fenced examples, linked markers, nonleading heading markers, and
markers outside the first table-header cell remain literal. Malformed markers
remain text. Existing requirement/decision anchors and typed reference targets
do not change.

Canonical term fragments use `#td--<global-id>` and are independent of the title.
Changing a term ID requires updating its declaration and references together.

## Behaviour

- **Typed specification pages (`prd`, `brd`, `trd`)** render an accessible
  metadata block with the frontmatter `id`, `status`, and `version` values.
- **Requirement codes (`:rc:`)** render anchors. Typed `:rr:` references link
  them; bare codes remain ordinary text.
- **Decision codes (`:dc:`)** retain document-qualified anchors and typed
  `:dr:` references.
- **Terms (`:td:` / `:tr:`)** retain global lowercase IDs, human-readable
  headings, and preferred-text links.
- Duplicate declaration occurrences are errors even within one file or when an
  inactive specification contains another occurrence.
- Core determines active term eligibility; Python does not maintain another
  terminology status policy.
- Strict terminology errors are checked across the whole discovered snapshot,
  including malformed declarations and unresolved references on pages other
  than the page currently rendering. No rendered consumer is needed to expose
  those errors.
- Non-strict builds report errors and keep unresolved references visibly
  authored. They never choose an arbitrary duplicate or invent a canonical
  link.
- Conflicting custom canonical heading IDs are errors; the renderer does not
  silently move a canonical target.
- Generated terminology tables omit invalid or non-renderable records, never
  copy definitions, and provide an explicit empty state.
- Cross-page links are guaranteed on a full `zensical build --clean`.
  Incremental `serve` can lag because the host only re-renders pages whose own
  source changed. Invalidating this semantic cache does not trigger a
  dependency-aware rebuild of unchanged consumers.

## Enable it

In `zensical.toml`:

```toml
[project.markdown_extensions.zensical_m16t]
# strict      = true          # fail on duplicates, unresolved references, term errors
# types       = ["rc", "dc"]  # requirement/decision types; terminology is always enabled
# docs_dir    = "docs"        # optional explicit content root
# config_root = "."           # optional workspace root containing m16t.toml
# css         = true          # inject metadata and badge styling
```

Supported release targets are Linux x86_64 and macOS Intel/Apple Silicon.
Windows is currently unsupported and excluded from release artifacts and
acceptance matrices.

The renderer requires Python 3.11+, Markdown 3.7+, and
`m16t-core==0.0.1`. Install matching binding and renderer wheels from the same
release. An old native response without terminology data is rejected explicitly;
it cannot silently produce an empty terminology index.

```sh
python -m pip install ./m16t_core-0.0.1-*.whl ./zensical_m16t-0.0.1-py3-none-any.whl
```

Choose the native wheel matching your Python version, operating system, and
architecture. Release assets are published at
<https://github.com/mbarakaja/m16t/releases>.
Consumers using a Git source must also supply the compatible native wheel;
changing only the renderer's Git tag does not install that dependency.

## Develop

See [local verification](../../README.md#develop) for how to build both wheels from this checkout, install them, and test the renderer.

The suite covers source scanning, binding compatibility, shared semantic
fixtures, terminology resolution, source ranges, cache invalidation,
protected-content parity, directive output, heading/TOC/permalink ordering,
strict errors, source-relative targets, and real clean site builds under
directory and flat URLs with a non-root deployment base. Existing light/dark
presentation and older-host integration coverage remains in place.
