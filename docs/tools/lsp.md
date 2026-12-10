# Language server (`m16t-lsp`)

`m16t-lsp` is a Language Server Protocol (LSP) server backed by `m16t-core`. It
brings live validation, completion, navigation, and safe renaming to any editor
or coding agent that speaks LSP over stdio.

## Setup

Configure your editor's Markdown LSP client to launch `m16t-lsp` over stdio and
pass the repository root as `workspaceFolders` or `rootUri`:

```sh
m16t-lsp
```

No configuration file is required. `m16t-lsp` discovers Markdown files from the
workspace root using the optional `m16t.toml` if present, and watches both
`m16t.toml` and Markdown files when the client supports dynamic file-watcher
registration.

## Supported capabilities

| Feature | LSP method | Details |
| --- | --- | --- |
| Diagnostics | `textDocument/publishDiagnostics` | Frontmatter errors, invalid codes, duplicate declarations or document IDs, unresolved references, and dependency cycles. |
| Incremental sync | `textDocument/didOpen`, `didChange`, `didClose` | Keeps open and unsaved buffers in sync with the workspace index. |
| Go to definition | `textDocument/definition` | Jump from `:rr:`, `:dr:`, and `:tr:` references to their declarations. |
| Find references | `textDocument/references` | Find all live references to a requirement, decision, rule, or term. |
| Hover | `textDocument/hover` | Shows graph kind, ID, source location, and bounded term definitions. |
| Completion | `textDocument/completion` | Suggests local declarations, known document IDs, term namespaces after `:tr:`, and valid metadata values. |
| Workspace symbols | `workspace/symbol` | Search across all indexed requirements, decisions, rules, and terms. |
| Rename | `textDocument/rename` | Safely renames requirement/decision codes and complete global term IDs across declarations and references (including unsaved buffers). Rejects malformed IDs and collisions; leaves preferred labels and protected code examples untouched. |
| File watching | `workspace/didChangeWatchedFiles` | Refreshes the workspace index when Markdown files or `m16t.toml` change on disk. |
| Graph queries | `workspace/executeCommand` (`m16t.graphQuery`) | Traverses upstream/downstream traceability relationships. |

### Current limitations

- `textDocument/codeAction` is advertised for capability negotiation, but no
  code actions are returned yet.
- Renaming document IDs is not yet implemented; rename currently targets
  requirement/decision codes and global term IDs.

Term navigation, definition hover, namespace completion after `:tr:`, and
workspace symbols also work in ordinary Markdown files without frontmatter.

## Using `m16t-lsp` from an agent

Agents with an LSP client can use `m16t-lsp` to inspect and edit specs without
loading an entire repository into context:

1. Launch `m16t-lsp` over stdio and initialize it with the repository root.
2. Open or synchronize the Markdown document being edited.
3. Read diagnostics to catch frontmatter errors or broken references early.
4. Use definition, references, hover, and workspace symbols to fetch only the
   relevant snippets.
5. Use rename when updating requirement, decision, or term identifiers.

### Graph query command (`m16t.graphQuery`)

To explore traceability neighborhoods programmatically, invoke
`workspace/executeCommand` with `m16t.graphQuery`:

```json
{
  "command": "m16t.graphQuery",
  "arguments": [
    {
      "target_id": "ORD-PRD-001/REQ-001",
      "depth": 2,
      "limit": 100,
      "direction": "both"
    }
  ]
}
```

- `target_id` must be an existing fully-qualified graph ID.
- `direction` is `"upstream"`, `"downstream"`, or `"both"`.
- `depth` of `-1` performs unbounded traversal up to `limit`.
- The response returns `nodes` and `edges` with source URIs and ranges so
  callers can read only the surrounding Markdown they need.
