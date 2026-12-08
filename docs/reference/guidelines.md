# Guidelines and rules

Guidelines capture reusable engineering standards (`guide-eng`) and UX/design
standards (`guide-design`). They use the same required frontmatter as other
specifications, with rule-specific code syntax, optional section grouping, and
optional device applicability.

## Authoring a guideline page

Set [`type`](frontmatter.md#type) to `guide-eng` or `guide-design` in
frontmatter (see the [Frontmatter catalog](frontmatter.md)), and declare rules
with [`:rc:`](markers.md#rc)`RNNN`:

```markdown
---
id: guide-py-001
type: guide-eng
title: Python testing guidelines
version: 1.0.0
owner: platform-team
updated_at: 2026-01-15
status: published
---

# Python testing guidelines

## Testing

### :rc:R001 Exercise real behavior

Tests must exercise the real implementation rather than asserting mock calls.
```

Folder hierarchy and navigation index pages are ordinary Markdown organization;
they do not create coded rule scopes. Navigation-only index pages do not need a
document type or ID.

### Rule code rules

- In guidelines, `:rc:` means **Rule Code**, using uppercase `R` followed by at
  least three digits (`R001`, `R002`, ..., `R1000`).
- Each guideline page owns its own independent sequence.
- Codes must be unique within the page, stable across reordering, and never
  reused. Keep retired-code records instead of deleting them and freeing their
  IDs.
- Plain table codes do not substitute for explicit `:rc:RNNN` declarations in
  guidelines.

## Grouping rules with Rule Code Sections

Guidelines can group rules into nested sections with `:rcs:<code> - <title>`:

```markdown
## :rcs:1 - Test documentation

Applies to automated tests.

### :rcs:1.1 - Descriptions

#### :rc:R001 Describe test intent

Tests must describe the behavior they verify.
```

How guideline Rule Code Sections work:

- **Flexible structure:** Unlike PRD requirement sections, guideline sections do
  not require tables, a uniform heading depth, or section-prefixed rule codes.
- **Stable identities:** Section codes are unique document-local numeric labels
  (including dotted labels such as `1.1`). Moving a rule between sections does
  not change its `RNNN` identity.
- **Heading-based nesting:** Markdown heading levels determine nesting, not the
  numeric spelling. An ordinary heading closes any open coded section at equal
  or higher heading depth.
- **Incremental adoption:** Context-only sections (without rules) and legacy
  unsectioned rules are both allowed.
- **Stable HTML anchors:** In Zensical, guideline sections receive `#rcs-<code>`
  anchors (such as `#rcs-1` and `#rcs-1.1`), independent of heading text. Link
  to them with standard Markdown links like `[Descriptions](testing.md#rcs-1.1)`.
  Conflicting custom heading IDs fail strict builds.

Keep section codes stable across title edits and moves; m16t does not
automatically allocate or renumber section codes.

## Device applicability

Guidelines support an optional `device` array in frontmatter for targeting
specific form factors:

```yaml
device:
  - web
  - tablet
```

Supported values are `web`, `phone`, and `tablet` (inline or block YAML arrays
are both accepted):

- **Omit `device`** for global applicability across all devices.
- Null values, empty arrays (`device: []`), duplicates, and unknown device names
  are rejected as validation errors rather than silently treated as global.
- `device` is only valid on `guide-eng` and `guide-design` documents.

## Referencing rules

Reference rules using `:rr:`:

- Local reference (same page): `:rr:R001`
- Cross-page reference (including from PRDs or TRDs): `:rr:guide-py-001/R001`

In the traceability graph, guideline declarations materialize as `Rule` nodes.

## Collecting and writing rules

Use the CLI to query, collect, or append rules safely:

```sh
# List engineering guideline documents
m16t query documents --type guide-eng --json

# Collect all active rules across guidelines
m16t rules --json

# Collect design rules applicable to phone (includes global rules)
m16t rules --type guide-design --device phone --json

# List rules declared in one guideline document
m16t query document guide-py-001 --kind rule --json

# Append a validated rule (allocates the next RNNN code automatically)
m16t write rule --request '{
  "target": {
    "path": "docs/guidelines/python/testing.md",
    "scope": "guide-eng",
    "sectionPrefix": "1.1"
  },
  "rule": {
    "title": "Describe test intent",
    "body": "Each test must describe the behavior it verifies."
  }
}'
```

Key behaviors of `m16t rules` and `m16t write rule`:

- **Collection (`m16t rules`)** includes both global rules and rules matching
  the requested `--device`. Omitted filters select both guideline types and all
  devices. Each record includes original rule Markdown, metadata, source ranges,
  qualified identity, and `sections` ancestry (outermost first, including
  introductory Markdown). Terminal documents (`superseded`, `deprecated`,
  `rejected`) are omitted; draft rules are included so consumers can apply their
  own lifecycle policy.
- **Allocation (`m16t write rule`)** locks the target file, allocates above the
  highest existing code without filling gaps, inserts beneath the selected
  `sectionPrefix` (or the sole section if only one exists), validates the
  result, and writes atomically. H6 sections can contain paragraph or list rules,
  but heading-rule allocation cannot insert below H6.
- **Updating `device`:** Use `m16t write meta` to set `device`, or
  `m16t write document` to remove `device` and restore global applicability.
