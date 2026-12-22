---
id: CLI-TRD-001
type: trd
title: CLI workspace and managed document interface
version: 0.1.0
owner: cli-engineering
updated_at: 2026-12-22
status: draft
depends_on:
  - CLI-PRD-003
---

# CLI workspace and managed document interface

## Context

[CLI capabilities and behavior](../prd/001-workspace-discovery.md) separates the :tr:m16t.cli.workspace from the managed document set. `apps/rs.m16t-cli/src/cli.rs` parses command arguments; `commands.rs` resolves paths, loads indexes, and dispatches mutations. `packages/rs.m16t-core/src/workspace.rs` owns project configuration, discovery, and the path membership predicate already used by document validation. Its current wildcard matcher checks the prefix and suffix around `*`; it is not a full path glob matcher.

## Goals

- Expose a shared CLI interface for selecting the workspace and overriding its managed document rules.
- Use the same effective rules for indexing and for explicitly targeted document operations.
- Keep configured settings and mutation safeguards intact.

## Non-goals

- Redesigning subcommands, their payloads, diagnostic formats, or write authorization.
- Making the CLI read embedder configuration such as Pi's `.a9u.toml`.
- Changing LSP or rendering interfaces.

## Requirements

The interface below implements the upstream PRD requirements. The verification plan checks them through the CLI and at the shared matcher boundary.

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-001 | Resolve workspace selection and effective include and exclude lists once per invocation and share them across all workspace-loading command forms. | One effective context prevents differences between commands and keeps project settings unchanged. | must | Run query, validation, and structured write commands against the same fixture with a single-list override; verify they use the same workspace and effective rules. | draft |
| REQ-002 | Use the same Core membership predicate for workspace discovery and explicit document targets. | A document that is outside the managed index must not become accessible through another command path. | must | Compare the discovered set against direct-target results for included, excluded, and non-Markdown fixture files. Verify rejected write targets remain unchanged. | draft |

## Design Constraints

- Build one workspace context per invocation: resolve and verify the directory, load its `m16t.toml`, and overlay each supplied filter list in memory. Pass that context to both index loading and direct-target handling, including reads, stdin validation, and every target in a structured write.
- Use one Core membership rule for discovery and explicit targets. Resolve targets against the workspace, verify containment using path components, and apply effective membership rules before reading target contents, overlaying stdin, taking write locks, or mutating. Preserve Core's existing Markdown extension check and built-in traversal exclusions, including its treatment of symlinks. Do not allow a filtered-out target to enter an index through an overlay.
- A matching directory applies recursively. Exact path rules and glob rules can coexist in either list; a document matches a list if it matches any entry. Compile glob rules once per invocation. Match against normalized workspace-relative paths with `/` separators. Proposed minimum syntax: `*` and `?` match within one component; `**` as a full component matches zero or more components. Quote globs in shell examples so the CLI receives the pattern unchanged. Document matcher differences before changing the semantics of existing configured patterns.
- Keep existing candidate validation, write mode, locking, and atomic-write behavior. Scope checks precede those steps; they do not replace them.

## Interfaces

Use shared options on each workspace-loading command form, including nested query, validation, requirements, and structured write forms. The examples place the options after the command or subcommand. Commands that do not load a workspace are unaffected.

| Option | Contract | PRD trace |
| --- | --- | --- |
| `--workspace <DIR>` | Select the base directory; a relative `DIR` is relative to the current working directory. If omitted, use the current working directory. Read project settings and resolve relative document targets from this base. | :rr:CLI-PRD-003/REQ-1.1-001, :rr:CLI-PRD-003/REQ-1.1-002, :rr:CLI-PRD-003/REQ-1.1-003 |
| `--include <PATH_OR_GLOB>` | Repeatable workspace-relative directory, file, or glob. When supplied, replace only `[workspace].includes` for the invocation. | :rr:CLI-PRD-003/REQ-1.2-003, :rr:CLI-PRD-003/REQ-1.2-004, :rr:CLI-PRD-003/REQ-1.2-005, :rr:CLI-PRD-003/REQ-1.2-009, :rr:CLI-PRD-003/REQ-1.2-012 |
| `--exclude <PATH_OR_GLOB>` | Repeatable workspace-relative directory, file, or glob. When supplied, replace only `[workspace].excludes` for the invocation. Exclusions win; built-in exclusions remain active. | :rr:CLI-PRD-003/REQ-1.2-006, :rr:CLI-PRD-003/REQ-1.2-007, :rr:CLI-PRD-003/REQ-1.2-008, :rr:CLI-PRD-003/REQ-1.2-009, :rr:CLI-PRD-003/REQ-1.2-010, :rr:CLI-PRD-003/REQ-1.2-011, :rr:CLI-PRD-003/REQ-1.2-012 |

An omitted option preserves the corresponding configured list. Without an effective inclusion list, all workspace Markdown is considered; without an effective exclusion list, only built-in exclusions apply. Non-Markdown files are never managed, and options never write back to project settings (:rr:CLI-PRD-003/REQ-1.2-001, :rr:CLI-PRD-003/REQ-1.2-002, :rr:CLI-PRD-003/REQ-1.2-013).

Workspace-wide operations use only the managed index. A direct target outside the workspace fails with `invalid-path`; a target inside the workspace but outside the managed set fails with `outside-discovery`, using the command's existing error output and nonzero exit behavior (:rr:CLI-PRD-003/REQ-1.1-004, :rr:CLI-PRD-003/REQ-1.2-014, :rr:CLI-PRD-003/REQ-1.2-015).

```sh
m16t validate --workspace /path/to/repo --include . \
  --exclude 'docs/tasks/**' --exclude 'docs/templates/**' --json
```

## Acceptance Criteria

- CLI integration tests: from a second directory, select a fixture workspace and verify settings and relative paths resolve there; omit the option and verify the current-directory default. Verify workspace-loading help lists the new options and that `--root` is rejected.
- Core and CLI fixture tests: cover recursive directories, exact files, globs with multiple components, mixed lists, defaults, independent overrides, exclusion precedence, built-in exclusions, and non-Markdown files. Assert discovery and direct-target membership agree. Verify project configuration stays unchanged or absent.
- Command tests: verify workspace lookup and validation omit excluded specs. Verify direct validation from disk and stdin, requirement listing, and structured writes reject excluded or out-of-workspace targets; rejected writes leave target contents unchanged. Cover sibling paths and symlink boundaries on supported platforms.

## Risks & Assumptions

- Removing `--root` breaks existing callers. Per issue #19, do not keep an alias. Update help, repository examples, and maintained embedders together; call out the one-for-one rename in release notes before publishing.
- Changing the matcher for configured patterns may affect other Core consumers. Compare existing configured examples with the proposed glob behavior and identify compatibility changes before rollout. Do not silently change established matching in other tools.

## Open Questions

- Product Author: confirm whether :rr:CLI-PRD-003/REQ-1.2-015 permits validation of candidate content or creation at a path that does not exist yet but matches the managed rules. The existing CLI has both stdin validation and a complete-document write; this draft does not settle how the PRD's managed-document boundary applies to those absent paths.
