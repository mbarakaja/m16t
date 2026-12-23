# CLI reference (`m16t`)

The `m16t` CLI validates Markdown specifications, queries traceability graphs
and declarations, collects guideline rules, and performs validated writes with
automatic code allocation.

All subcommands accept `--workspace <DIR>` before or after the subcommand.
Relative workspace directories resolve from the current working directory,
which is also the default when the option is omitted. Commands accept `--json`
for machine-readable output. Run `m16t --help` or `m16t <subcommand> --help` for
live usage details.

## `m16t validate`

Validate the entire workspace or a single document against the workspace index.

```sh
# Validate the whole workspace (default)
m16t validate
m16t --workspace ../other-project validate workspace --json

# Validate one document on disk
m16t validate document docs/spec.md --json

# Validate candidate document content from stdin
cat docs/spec.md | m16t validate document docs/spec.md --stdin --json
```

| Option | Description |
| --- | --- |
| `SCOPE` | `workspace` (default) or `document` |
| `PATH` | Workspace-relative path (required when `SCOPE` is `document`) |
| `--stdin` | Read document content from stdin instead of disk (`document` scope only) |
| `--workspace <DIR>` | Workspace directory (default: current working directory) |
| `--json` | Emit machine-readable JSON |

## `m16t query`

Query traceability relationships, documents, declarations, and terminology.

### Graph traversal

Inspect upstream and downstream connections for any fully-qualified graph ID
(document, requirement, decision, rule, or term):

```sh
m16t query graph ORD-PRD-001/REQ-001
m16t query graph ORD-PRD-001/REQ-001 --direction upstream --depth -1 --limit 50 --json

# Shorthand without the `graph` keyword
m16t query ORD-PRD-001/REQ-001
```

| Option | Default | Description |
| --- | --- | --- |
| `--direction <DIR>` | `both` | `upstream`, `downstream`, or `both` |
| `--depth <N>` | `2` | Maximum traversal depth (`-1` for unbounded) |
| `--limit <N>` | `100` | Maximum number of nodes returned |

### Listing and inspecting documents

```sh
# List documents of a given type
m16t query documents --type prd --json
m16t query documents --type guide-eng --query testing --json

# Inspect declarations in one document
m16t query document ORD-PRD-001 --json
m16t query document ORD-PRD-001 --kind requirement --json
m16t query document guide-py-001 --kind rule --json
```

| Option | Applies to | Description |
| --- | --- | --- |
| `--type <TYPE>` | `documents` | Required. One of `prd`, `brd`, `trd`, `adr`, `amendment`, `guide-eng`, `guide-design`. |
| `--query <TEXT>` | `documents` | Case-insensitive match against document ID, title, path, or status. |
| `--kind <KIND>` | `document` | Filter declarations by `requirement`, `decision`, or `rule`. |

### Querying terminology

```sh
# List all active terms (sorted by preferred term, then ID)
m16t query terms --json

# Filter by owning platform or platform.domain
m16t query terms --owner example.tenant --json

# Filter by exact workspace-relative path
m16t query terms --path docs/concepts/tenant.md --json

# Inspect a single term by global ID
m16t query term example.tenant.member --json
```

## `m16t rules`

Collect active guideline rules across the workspace in deterministic source
order, including section ancestry and original rule Markdown.

```sh
# Collect all rules (guide-eng and guide-design, all devices)
m16t rules --json

# Filter by guideline type and device (always includes global rules)
m16t rules --type guide-design --device phone --json
```

| Option | Description |
| --- | --- |
| `--type <TYPE>` | `guide-eng` or `guide-design` (omit for both) |
| `--device <DEVICE>` | `web`, `phone`, or `tablet` (omit for all devices; global rules are always included) |
| `--workspace <DIR>` | Workspace directory (default: current working directory) |
| `--json` | Emit machine-readable JSON |

Terminal documents (`superseded`, `deprecated`, `rejected`) are omitted. Draft
rules are included; consumers apply their own adoption policy.

## `m16t requirements`

List or append rows in structured requirement tables (`:rt:Code`).

```sh
# List requirement rows in a document
m16t requirements list docs/spec.md --json

# Append a validated row with automatic code allocation
m16t requirements add docs/spec.md \
  --type prd \
  --text "Tenant admins can export orders as CSV" \
  --reasoning "Needed for audits and migrations" \
  --priority should \
  --acceptance "Export downloads valid RFC 4180 CSV" \
  --status draft \
  --json
```

| Option (`add`) | Default | Description |
| --- | --- | --- |
| `PATH` | — | Workspace-relative document path |
| `--text <TEXT>` | — | Required. Requirement statement. |
| `--reasoning <TEXT>` | — | Required. Why the requirement exists. |
| `--priority <LEVEL>` | `should` | Requirement priority |
| `--acceptance <TEXT>` | — | Acceptance criterion (repeat for multiple criteria) |
| `--status <STATUS>` | `draft` | Requirement lifecycle status |
| `--type <TYPE>` | — | Expected document type (`prd`, `brd`, or `trd`) |
| `--section-prefix <PREFIX>` | — | Target requirement section prefix (for example `7.2`) |
| `--table-ordinal <N>` | — | Target requirement table ordinal in source order |

## `m16t write`

Perform atomic, validated specification writes driven by a JSON `--request`
payload.

| Subcommand | Purpose |
| --- | --- |
| `m16t write meta` | Patch frontmatter metadata on one or more explicit targets |
| `m16t write document` | Write a complete document through the Core validation boundary |
| `m16t write requirement` | Write a requirement using the code allocator |
| `m16t write decision` | Write a decision using the code allocator |
| `m16t write rule` | Append a guideline rule using document-local `RNNN` allocation |

Example:

```sh
m16t write rule --workspace . --json --request '{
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

Each write operation locks the target file, validates the resulting document
against the workspace rules, and writes atomically.
