---
id: CLI-TRD-001
type: trd
title: CLI interface
version: 0.1.0
owner: cli-engineering
updated_at: 2026-12-22
status: draft
depends_on:
  - CLI-PRD-003
---

# CLI interface

## Context

This TRD defines the public m16t CLI interface for meeting the requirements in the [CLI capabilities and behavior PRD](../prd/001-workspace-discovery.md). It maps CLI options and invocation syntax to the PRD’s requirements for :tr:m16t.cli.workspace selection and managed documents.

## Goals

- Expose a shared CLI interface for selecting the workspace and overriding its managed document rules.
- Use the same effective rules for indexing and for explicitly targeted document operations.
- Keep configured settings and mutation safeguards intact.

## Non-goals

- Planning migration from previous CLI interfaces.
- Redesigning subcommands, their payloads, diagnostic formats, or write authorization.
- Reading configuration owned by external integrations.
- Changing LSP or rendering interfaces.

## Requirements

See the scoped requirements under Root-level arguments.

## Interfaces

### Root-level arguments

These options are shared by every command that loads a workspace, including nested query, validation, requirements, and structured write commands. Commands that do not load a workspace are unaffected.

#### :rcs:1.1 - `--workspace <DIR>`
| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-1.1-001 | `--workspace <DIR>` must select the workspace directory (:rr:CLI-PRD-003/REQ-1.1-001). | A command can operate on another workspace without changing directories. | must | Start in directory A, pass B's absolute path to `--workspace`, and verify that the command finds a document unique to B and not one unique to A. | draft |
| REQ-1.1-002 | A relative `--workspace` value must resolve from the current working directory (:rr:CLI-PRD-003/REQ-1.1-001). | Workspace selection can use a relative path without requiring an absolute path. | must | From directory A, pass `--workspace ../B` and verify that the command operates on sibling directory B. | draft |
| REQ-1.1-003 | If `--workspace` is omitted, the current working directory must be the workspace (:rr:CLI-PRD-003/REQ-1.1-002). | Commands run from the intended workspace need no explicit selection. | must | Run from directory A without `--workspace` and verify that the command operates on A. | draft |
| REQ-1.1-004 | The CLI must load project settings from `m16t.toml` in the selected workspace (:rr:CLI-PRD-003/REQ-1.1-003). | The selected project's settings must govern the operation. | must | Give directories A and B different settings. Run from A with workspace B selected and verify that B's settings apply. | draft |
| REQ-1.1-005 | Relative document paths must resolve from the selected workspace (:rr:CLI-PRD-003/REQ-1.1-003). | Document targets must stay relative to the project the command operates on. | must | Put different documents at the same relative path in A and B. Run from A with workspace B selected and verify that the relative path resolves to B's document. | draft |

#### :rcs:1.2 - `--include <PATH_OR_GLOB>`
| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-1.2-001 | `--include <PATH_OR_GLOB>` must accept multiple occurrences and include documents matching any supplied value, subject to exclusions (:rr:CLI-PRD-003/REQ-1.2-009). | One invocation may need several inclusion rules. | must | Repeat the option with a directory, a document outside it, and a glob. Verify the included set is the union of those matches when no exclusions apply. | draft |
| REQ-1.2-002 | Supplied `--include` values must replace only `[workspace].includes` for that invocation (:rr:CLI-PRD-003/REQ-1.2-012). | An inclusion override must not discard configured exclusions. | must | Override configured inclusions. Verify the configured inclusion is not applied and the configured exclusion still applies. | draft |
| REQ-1.2-003 | `--include` must accept a workspace-relative directory and include documents in that directory and its subdirectories (:rr:CLI-PRD-003/REQ-1.2-003). | A directory can be selected without listing each document. | must | Include a directory and verify its nested documents are included but sibling directories are not. | draft |
| REQ-1.2-004 | `--include` must accept the workspace-relative path of an individual document (:rr:CLI-PRD-003/REQ-1.2-004). | A single document can be selected without selecting its directory. | must | Include one document by path and verify its neighboring document is not included. | draft |
| REQ-1.2-005 | `--include` must accept globs matched against workspace-relative paths (:rr:CLI-PRD-003/REQ-1.2-005). | A glob can select related documents across directories. | must | Include a glob matching documents in two directories and verify that matching documents are included and a nonmatching document is not. | draft |
| REQ-1.2-006 | If `--include` is omitted, the CLI must use `[workspace].includes` when configured (:rr:CLI-PRD-003/REQ-1.2-012). | The project's configured scope must apply without repeating it on the command line. | must | Configure an inclusion, omit `--include`, and verify the configured inclusion determines the included set. | draft |
| REQ-1.2-007 | If neither `--include` nor project settings supply inclusion rules, the CLI must include all workspace documents except those excluded (:rr:CLI-PRD-003/REQ-1.2-002). | The whole workspace can be used without listing inclusion rules. | must | Run without inclusion rules and verify documents in the workspace and its subdirectories are included unless excluded. | draft |

#### :rcs:1.3 - `--exclude <PATH_OR_GLOB>`
| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-1.3-001 | `--exclude <PATH_OR_GLOB>` must accept multiple occurrences and exclude documents matching any supplied value (:rr:CLI-PRD-003/REQ-1.2-009). | One invocation may need several exclusion rules. | must | Repeat the option with a directory, a document outside it, and a glob. Verify all matches are excluded and an otherwise managed nonmatching document remains managed. | draft |
| REQ-1.3-002 | Supplied `--exclude` values must replace only `[workspace].excludes` for that invocation (:rr:CLI-PRD-003/REQ-1.2-012). | An exclusion override must not discard configured inclusions. | must | Override configured exclusions. Verify the configured exclusion is not applied and the configured inclusion still applies. | draft |
| REQ-1.3-003 | `--exclude` must accept a workspace-relative directory and exclude documents in that directory and its subdirectories (:rr:CLI-PRD-003/REQ-1.2-006). | A directory can be omitted without listing each document. | must | Exclude a directory and verify its nested documents are omitted but documents in a sibling directory remain managed. | draft |
| REQ-1.3-004 | `--exclude` must accept the workspace-relative path of an individual document (:rr:CLI-PRD-003/REQ-1.2-007). | One document can be omitted without excluding its directory. | must | Exclude one document by path and verify its neighboring document remains managed. | draft |
| REQ-1.3-005 | `--exclude` must accept globs matched against workspace-relative paths (:rr:CLI-PRD-003/REQ-1.2-008). | A glob can omit related documents across directories. | must | Exclude a glob matching documents in two directories and verify matching documents are omitted while a nonmatching document remains managed. | draft |
| REQ-1.3-006 | If `--exclude` is omitted, the CLI must use `[workspace].excludes` when configured (:rr:CLI-PRD-003/REQ-1.2-012). | Project exclusions must apply without repeating them on the command line. | must | Configure an exclusion, omit `--exclude`, and verify that the configured exclusion still applies. | draft |
| REQ-1.3-007 | A document matching an effective exclusion rule must be omitted even if it matches an inclusion rule (:rr:CLI-PRD-003/REQ-1.2-010). | Exclusions narrow the managed set even when inclusions are broad. | must | Include and exclude the same document, then verify that it is not managed. | draft |
| REQ-1.3-008 | Built-in exclusions must apply regardless of the supplied or configured rules (:rr:CLI-PRD-003/REQ-1.2-002, :rr:CLI-PRD-003/REQ-1.2-011). | Invocation options and project settings must not reintroduce built-in exclusions into the managed set. | must | Verify a document subject to a built-in exclusion remains unmanaged with no exclusion rules and when explicitly included alongside an `--exclude` override. | draft |

### Shared behavior

Non-Markdown files are never managed, and workspace options never write back to project settings (:rr:CLI-PRD-003/REQ-1.2-001, :rr:CLI-PRD-003/REQ-1.2-013).

Workspace-wide operations use only the managed index. A direct target outside the workspace fails with `invalid-path`; a target inside the workspace but outside the managed set fails with `outside-discovery`, using the command's existing error output and nonzero exit behavior (:rr:CLI-PRD-003/REQ-1.1-004, :rr:CLI-PRD-003/REQ-1.2-014, :rr:CLI-PRD-003/REQ-1.2-015).

```sh
m16t validate --workspace /path/to/repo --include . \
  --exclude 'docs/tasks/**' --exclude 'docs/templates/**' --json
```

## Design Constraints

- Build one workspace context per invocation: resolve and verify the directory, load its `m16t.toml`, and overlay each supplied filter list in memory. Pass that context to both index loading and direct-target handling, including reads, stdin validation, and every target in a structured write.
- Use one Core membership rule for discovery and explicit targets. Resolve targets against the workspace, verify containment using path components, and apply effective membership rules before reading target contents, overlaying stdin, taking write locks, or mutating. Preserve Core's existing Markdown extension check and built-in traversal exclusions, including its treatment of symlinks. Do not allow a filtered-out target to enter an index through an overlay.
- A matching directory applies recursively. Exact path rules and glob rules can coexist in either list; a document matches a list if it matches any entry. Compile glob rules once per invocation. Match against normalized workspace-relative paths with `/` separators. Proposed minimum syntax: `*` and `?` match within one component; `**` as a full component matches zero or more components. Quote globs in shell examples so the CLI receives the pattern unchanged. Document matcher differences before changing the semantics of existing configured patterns.
- Keep existing candidate validation, write mode, locking, and atomic-write behavior. Scope checks precede those steps; they do not replace them.

## Acceptance Criteria

- CLI integration tests: from a second directory, select a fixture workspace and verify settings and relative paths resolve there; omit the option and verify the current-directory default. Verify workspace-loading help lists `--workspace`, `--include`, and `--exclude`.
- Core and CLI fixture tests: cover recursive directories, exact files, globs with multiple components, mixed lists, defaults, independent overrides, exclusion precedence, built-in exclusions, and non-Markdown files. Assert discovery and direct-target membership agree. Verify project configuration stays unchanged or absent.
- Command tests: verify workspace lookup and validation omit excluded specs. Verify direct validation from disk and stdin, requirement listing, and structured writes reject excluded or out-of-workspace targets; rejected writes leave target contents unchanged. Cover sibling paths and symlink boundaries on supported platforms.

## Risks & Assumptions

- Changing the matcher for configured patterns may affect other Core consumers. Compare existing configured examples with the proposed glob behavior and identify compatibility changes before rollout. Do not silently change established matching in other tools.

## Open Questions

- Product Author: confirm whether :rr:CLI-PRD-003/REQ-1.2-015 permits validation of candidate content or creation at a path that does not exist yet but matches the managed rules. The existing CLI has both stdin validation and a complete-document write; this draft does not settle how the PRD's managed-document boundary applies to those absent paths.
