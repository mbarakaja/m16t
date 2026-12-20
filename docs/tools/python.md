# Python bindings (`m16t_core`)

The `m16t_core` Python package exposes the Rust `m16t-core` parser, validator,
and workspace indexer to Python tools. It contains no HTML or Zensical logic;
the [`zensical_m16t`](zensical.md) extension builds on top of it.

## Install

Once the PyPI release is available, install the native bindings on their own:

```sh
python -m pip install m16t-core
```

Neither Zensical nor `zensical-m16t` is required. Pip chooses a prebuilt wheel
on [supported platforms](zensical.md#supported-platforms). To build locally
from a checkout instead, run `maturin develop --manifest-path packages/py.m16t.core/Cargo.toml`.

## Parsing and indexing API

All parsing and indexing functions return JSON strings representing the Rust
core data model.

### Parse a single document

```python
import json
import m16t_core

document = json.loads(
    m16t_core.parse_document_json("docs/prd.md", source_text)
)
```

Local references returned by `parse_document_json` start unresolved. Use a
workspace index for cross-file resolution, active-source eligibility, duplicate
detection, and full diagnostics.

### Build a workspace index

The in-memory document-list API is the primary interface:

```python
import json
import m16t_core

workspace = json.loads(
    m16t_core.build_workspace_index_from_documents([
        {"path": "product/prd.md", "text": prd_text},
        {"path": "concepts/tenant.md", "text": terms_text},
    ])
)
```

For filesystem workspaces, use the convenience wrapper (`content_root` and
optional `config_root` containing `m16t.toml` are independent):

```python
workspace = json.loads(
    m16t_core.build_workspace_index(
        content_root="docs",
        config_root=".",
    )
)
```

## Working with the workspace snapshot

### Terminology collections

Both `parse_document_json` and the workspace index APIs expose
`term_declarations` and `term_references`:

```python
terms = workspace["term_declarations"]
member = next(
    (term for term in terms if term["id"] == "example.tenant.member"),
    None,
)
usages = [
    ref
    for ref in workspace["term_references"]
    if ref["id"] == "example.tenant.member"
]
diagnostics_by_path = workspace["diagnostics"]
```

Each term declaration includes its unchanged global `id`, `kind: "term"`, plain
`preferred_term`, `heading_markdown`, `heading_level`, owning `platform` and
`domain`, `source` metadata, `id_range`, `heading_range`, `definition_range`,
`section_range`, and original definition Markdown. Source ranges use zero-based
lines and UTF-8 byte columns.

### Guidelines and rule sections

Guideline documents (`guide-eng`, `guide-design`) include optional `device`
metadata (`None` means global) and `rule_sections` (code, authored title,
parent code, heading level, source/section ranges, and introductory Markdown).
Each rule declaration's `rule_section` identifies its innermost coded section
independently of its `RNNN` identity.

## Validation helpers

`m16t_core` also exposes shared syntax validators:

```python
# Validate global term IDs (strict lowercase 3-segment format)
assert m16t_core.is_valid_term_id("example.tenant.member")
assert not m16t_core.is_valid_term_id("Example.tenant.member")
assert not m16t_core.is_valid_term_id("example.tenant.member.extra")

# Validate requirement/rule codes (first argument: True for requirement/rule, False for decision)
assert m16t_core.is_valid_code(True, "REQ-001")
assert m16t_core.is_valid_code(True, "R001")
assert m16t_core.is_valid_code(False, "D1")
```

For document-type-aware validation (for example ensuring `R001` is only used in
guidelines), use `parse_document_json` or a workspace index.
