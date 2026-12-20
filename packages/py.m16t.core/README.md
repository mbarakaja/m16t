# m16t-core

Python bindings for the Rust `m16t-core` traceability parser and validator.

## Install

Once published on PyPI, install with `python -m pip install m16t-core`.
Pip selects a prebuilt native wheel without Zensical or `zensical-m16t`.

## API

```python
import json
import m16t_core

document = json.loads(
    m16t_core.parse_document_json("docs/prd.md", source_text)
)
```

The binding exposes the Rust core's parsed document and deterministic workspace
index models as JSON and shares its normalization and validation helpers:

```python
workspace = json.loads(
    m16t_core.build_workspace_index_from_documents([
        {"path": "product/prd.md", "text": source_text},
    ])
)

workspace = json.loads(
    m16t_core.build_workspace_index(
        content_root="docs",
        config_root=".",
    )
)
```

The document-input API is the primary API. The filesystem API is a convenience
wrapper; `content_root` and the optional `config_root` are independent. The
binding contains no HTML or Zensical behavior; the Zensical extension is
responsible for rendering anchors and links.

### Guidelines

Matching 0.0.1 builds parse `guide-eng` and `guide-design` pages, explicit
`:rc:RNNN` rules, and `:rr:` rule references using the same source-range and
workspace APIs. Metadata includes optional `device`; `None` means global.
Guideline documents also expose `rule_sections` (code, authored title, parent,
heading level, source/section ranges, and introductory Markdown). Declaration
`rule_section` names the innermost coded section; it is independent of the rule's
identity and of PRD `section_prefix` table semantics. The shared parser supports
nested prose/rule sections without imposing requirement-table constraints.
Document IDs are project-owned safe tokens, not a hardcoded type/prefix scheme.
Use the document parser for type-aware declaration validation; the shared
`is_valid_code(True, code)` helper recognizes both requirement and rule families.
CLI `m16t rules` provides device-filtered collection including globals.

### Terminology

The parser and both workspace APIs include additive `term_declarations` and
`term_references` collections. Declaration records retain `heading_level`;
heading references also expose Core-authored heading level, full range, and
content range for faithful presentation without another Markdown grammar. Ordinary Markdown sources do not need
specification frontmatter to contribute terminology.

A declaration contains its unchanged global `id`, `kind: "term"`, plain
`preferred_term`, source `heading_markdown`, owning `platform` and `domain`,
`source` metadata, `id_range`, `heading_range`, `definition_range`,
`section_range`, and original definition Markdown. Source ranges use zero-based
lines and UTF-8 byte columns.

A reference contains the authored global `id`, marker `source`, `id_range`, and
`resolved`. Local parser references start unresolved; use a workspace result for
cross-file resolution, active-source eligibility, duplicate detection, and
diagnostics. An ambiguous declaration never becomes an arbitrary canonical
target.

The workspace collections provide a shared terminology query snapshot:

```python
terms = workspace["term_declarations"]
member = next(
    (term for term in terms if term["id"] == "example.tenant.member"),
    None,
)
usages = [
    reference
    for reference in workspace["term_references"]
    if reference["id"] == "example.tenant.member"
]
diagnostics_by_path = workspace["diagnostics"]
```

Use the dedicated validator without requirement-code normalization:

```python
assert m16t_core.is_valid_term_id("example.tenant.member")
assert not m16t_core.is_valid_term_id("Example.tenant.member")
assert not m16t_core.is_valid_term_id("example.tenant.member.extra")
```

Term semantics, discovery, protected regions, source positions, and validation
remain implemented by the Rust core. The binding has no independent terminology
parser.

## Compatibility

The PyPI release matrix covers standard CPython 3.11–3.14 on macOS Intel and
Apple Silicon, Windows x64, and Linux x86-64 and ARM64 (glibc 2.17+ or musl
1.2+).

Install matching binding and renderer releases.
`zensical-m16t` rejects a native response without terminology collections
rather than silently rendering an empty terminology index. Python 3.11 or newer
is required.

## Develop

```sh
maturin develop --manifest-path packages/py.m16t.core/Cargo.toml
```
