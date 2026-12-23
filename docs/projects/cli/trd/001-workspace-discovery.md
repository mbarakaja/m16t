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

This TRD defines the public m16t CLI interface for meeting the requirements in the [CLI capabilities and behavior PRD](../prd/001-workspace-discovery.md). It currently specifies the shared CLI options and behavior for :tr:m16t.cli.workspace selection and managed document inclusion and exclusion (`CLI-PRD-003` sections `1.1` and `1.2`).

## Goals

- Expose a shared CLI option set (`--workspace`, `--include`, `--exclude`) for selecting a workspace and overriding its managed document rules per invocation.
- Apply one consistent membership rule across workspace discovery and direct document targets.
- Keep configured project settings (`m16t.toml`) intact and unchanged by invocation overrides.

## Interfaces

Workspace-loading CLI commands share three options: `--workspace <DIR>`, `--include <PATH_OR_GLOB>`, and `--exclude <PATH_OR_GLOB>`. Each option is accepted either before or after the subcommand. Commands that do not load a workspace are unaffected.

```sh
m16t --workspace /path/to/repo --include . \
  --exclude 'docs/tasks/**' --exclude 'docs/templates/**' validate

m16t validate --workspace /path/to/repo --include . \
  --exclude 'docs/tasks/**' --exclude 'docs/templates/**'
```

### :rcs:1.1 - `--workspace` argument

A :tr:m16t.cli.workspace is the root directory for a project's Markdown specifications and optional `m16t.toml`, and serves as the base for resolving relative document paths.

```sh
m16t validate --workspace /path/to/repo
m16t validate --workspace ../other-repo
m16t validate # defaults to the current working directory
```

| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.1-001 | `--workspace <DIR>` must select the workspace directory and fail with `invalid-workspace` if the path does not exist or is not a directory (:rr:CLI-PRD-003/REQ-1.1-001). | A command can operate on another workspace without changing directories, and invalid workspace paths fail early with a predictable error code. | Start in directory A, pass B's absolute path to `--workspace`, and verify the command operates on B. Pass a nonexistent path and a regular file path and verify both fail with `invalid-workspace`. | draft |
| REQ-1.1-002 | A relative `--workspace` value must resolve from the current working directory (:rr:CLI-PRD-003/REQ-1.1-001). | Workspace selection can use a relative path without requiring an absolute path. | From directory A, pass `--workspace ../B` and verify that the command operates on sibling directory B. | draft |
| REQ-1.1-003 | If `--workspace` is omitted, the current working directory must be the workspace (:rr:CLI-PRD-003/REQ-1.1-002). | Commands run from the intended workspace need no explicit selection. | Run from directory A without `--workspace` and verify that the command operates on A. | draft |
| REQ-1.1-004 | The CLI must load project settings from `m16t.toml` in the selected workspace and fail with `workspace-config` if the file is malformed (:rr:CLI-PRD-003/REQ-1.1-003). | The selected project's settings must govern the operation, and broken configuration must not be silently ignored. | Give directories A and B different settings. Run from A with workspace B selected and verify that B's settings apply. Corrupt B's `m16t.toml` and verify the command fails with `workspace-config`. | draft |
| REQ-1.1-005 | Relative document paths must resolve from the selected workspace (:rr:CLI-PRD-003/REQ-1.1-003). | Document targets must stay relative to the project the command operates on. | Put different documents at the same relative path in A and B. Run from A with workspace B selected and verify that the relative path resolves to B's document. | draft |

### :rcs:1.2 - `--include` argument

Selects which workspace documents are managed for an invocation, replacing `[workspace].includes` without changing configured exclusions.

| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.2-001 | `--include <PATH_OR_GLOB>` must accept multiple occurrences and include documents matching any supplied value, subject to exclusions (:rr:CLI-PRD-003/REQ-1.2-009). | One invocation may need several inclusion rules. | Repeat the option with a directory, a document outside it, and a glob. Verify the included set is the union of those matches when no exclusions apply. | draft |
| REQ-1.2-002 | Supplied `--include` values must replace only `[workspace].includes` for that invocation (:rr:CLI-PRD-003/REQ-1.2-012). | An inclusion override must not discard configured exclusions. | Override configured inclusions. Verify the configured inclusion is not applied and the configured exclusion still applies. | draft |
| REQ-1.2-003 | `--include` must accept a workspace-relative directory (including `.` for the workspace root) and include documents in that directory and its subdirectories (:rr:CLI-PRD-003/REQ-1.2-003). | A directory or the whole workspace can be selected without listing each document. | Include a directory and verify its nested documents are included while sibling directories are not; include `.` over configured inclusions and verify all non-excluded workspace documents are included. | draft |
| REQ-1.2-004 | `--include` must accept the workspace-relative path of an individual document (:rr:CLI-PRD-003/REQ-1.2-004). | A single document can be selected without selecting its directory. | Include one document by path and verify its neighboring document is not included. | draft |
| REQ-1.2-005 | `--include` must accept globs matched against workspace-relative paths (:rr:CLI-PRD-003/REQ-1.2-005). | A glob can select related documents across directories. | Include a glob matching documents in two directories and verify that matching documents are included and a nonmatching document is not. | draft |
| REQ-1.2-006 | If `--include` is omitted, the CLI must use `[workspace].includes` when configured (:rr:CLI-PRD-003/REQ-1.2-012). | The project's configured scope must apply without repeating it on the command line. | Configure an inclusion, omit `--include`, and verify the configured inclusion determines the included set. | draft |
| REQ-1.2-007 | If neither `--include` nor `[workspace].includes` supplies non-empty inclusion rules (including when `m16t.toml` is absent, omits `includes`, or sets `includes = []`), the CLI must include all workspace documents except those excluded (:rr:CLI-PRD-003/REQ-1.2-002). | The whole workspace can be used without listing inclusion rules, and an empty `includes = []` does not silently hide all documents. | Run without `m16t.toml`, with `m16t.toml` omitting `includes`, and with `includes = []`; verify documents in the workspace and its subdirectories are included unless excluded. | draft |

### :rcs:1.3 - `--exclude` argument

Omits matching documents from the managed set for an invocation, replacing `[workspace].excludes` and taking precedence over inclusions.

| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.3-001 | `--exclude <PATH_OR_GLOB>` must accept multiple occurrences and exclude documents matching any supplied value (:rr:CLI-PRD-003/REQ-1.2-009). | One invocation may need several exclusion rules. | Repeat the option with a directory, a document outside it, and a glob. Verify all matches are excluded and an otherwise managed nonmatching document remains managed. | draft |
| REQ-1.3-002 | Supplied `--exclude` values must replace only `[workspace].excludes` for that invocation (:rr:CLI-PRD-003/REQ-1.2-012). | An exclusion override must not discard configured inclusions. | Override configured exclusions. Verify the configured exclusion is not applied and the configured inclusion still applies. | draft |
| REQ-1.3-003 | `--exclude` must accept a workspace-relative directory and exclude documents in that directory and its subdirectories (:rr:CLI-PRD-003/REQ-1.2-006). | A directory can be omitted without listing each document. | Exclude a directory and verify its nested documents are omitted while documents in a sibling directory remain managed. | draft |
| REQ-1.3-004 | `--exclude` must accept the workspace-relative path of an individual document (:rr:CLI-PRD-003/REQ-1.2-007). | One document can be omitted without excluding its directory. | Exclude one document by path and verify its neighboring document remains managed. | draft |
| REQ-1.3-005 | `--exclude` must accept globs matched against workspace-relative paths (:rr:CLI-PRD-003/REQ-1.2-008). | A glob can omit related documents across directories. | Exclude a glob matching documents in two directories and verify matching documents are omitted while a nonmatching document remains managed. | draft |
| REQ-1.3-006 | If `--exclude` is omitted, the CLI must use `[workspace].excludes` when configured (:rr:CLI-PRD-003/REQ-1.2-012). | Project exclusions must apply without repeating them on the command line. | Configure an exclusion, omit `--exclude`, and verify that the configured exclusion still applies. | draft |
| REQ-1.3-007 | A document matching an effective exclusion rule must be omitted even if it matches an inclusion rule (:rr:CLI-PRD-003/REQ-1.2-010). | Exclusions narrow the managed set even when inclusions are broad. | Include and exclude the same document, then verify that it is not managed. | draft |
| REQ-1.3-008 | Built-in exclusions (dot-prefixed entries including `.git`, `node_modules`, `target`, and symlinks) must apply regardless of the supplied or configured rules (:rr:CLI-PRD-003/REQ-1.2-002, :rr:CLI-PRD-003/REQ-1.2-011). | Invocation options and project settings must not reintroduce built-in exclusions into the managed set. | Verify a document subject to a built-in exclusion remains unmanaged with no exclusion rules and when explicitly included alongside an `--exclude` override. | draft |

### :rcs:1.4 - Shared behavior

Cross-cutting rules for option placement, validation errors, `m16t.toml` immutability, and workspace boundary enforcement across workspace-loading commands.

| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.4-001 | Non-Markdown files must never be managed, even when they match an inclusion rule (:rr:CLI-PRD-003/REQ-1.2-001). | Workspaces contain non-specification files that must not enter discovery or pass membership checks. | Place a Markdown file and a non-Markdown file in an included directory and target both with an inclusion glob. Verify only the Markdown file is managed. | draft |
| REQ-1.4-002 | Workspace and filter options must apply only in memory for the current invocation and must not create or modify `m16t.toml` (:rr:CLI-PRD-003/REQ-1.2-013). | One-run overrides must not persist into project configuration. | Run with `--workspace`, `--include`, and `--exclude` against a workspace with `m16t.toml` and one without. Verify the existing file is unchanged and no new file is created. | draft |
| REQ-1.4-003 | Workspace-wide operations must operate only on managed documents and ignore unmanaged ones (:rr:CLI-PRD-003/REQ-1.2-014). | Excluded files must not appear in workspace-wide results or diagnostics. | With one managed spec and one excluded spec, run workspace-wide discovery and verify only the managed spec is included. | draft |
| REQ-1.4-004 | A direct document target resolving outside the selected workspace must fail with `invalid-path` before reading or mutating (:rr:CLI-PRD-003/REQ-1.1-004). | Enforces the workspace as a strict boundary against `..` traversal, absolute paths, and symlink escapes. | Target a document outside the selected workspace via `..`, absolute path, and symlink. Verify each fails with `invalid-path` without reading or modifying the target. | draft |
| REQ-1.4-005 | A direct document target inside the workspace that is not managed under the effective rules (including excluded paths, non-Markdown files, and symlinks pointing inside the workspace) must fail with `outside-discovery` before reading or mutating (:rr:CLI-PRD-003/REQ-1.2-015). | Direct operations must respect the same inclusion, exclusion, built-in exclusion, and Markdown-only rules as workspace discovery. | Target an excluded Markdown document, a non-Markdown file, and a symlink pointing inside the workspace directly. Verify each fails with `outside-discovery` without modifying the target. | draft |
| REQ-1.4-006 | `--workspace`, `--include`, and `--exclude` must be accepted either before or after the subcommand on workspace-loading commands (:rr:CLI-PRD-003/REQ-1.1-001, :rr:CLI-PRD-003/REQ-1.2-009). | Supports both interactive subcommand-first usage and scripted/aliased invocations with shared prefix flags. | Run a workspace-loading command with `--workspace`, `--include`, and `--exclude` before the subcommand and again after the subcommand; verify both invocations produce identical results. | draft |
| REQ-1.4-007 | Invalid `--include` or `--exclude` values (empty values, absolute paths, `..` escaping the workspace, or malformed glob syntax) must fail with `invalid-option` before scanning or mutating (:rr:CLI-PRD-003/REQ-1.2-009). | Malformed filter rules must fail fast with a predictable error instead of silently matching nothing or escaping the workspace. | Pass an empty value, an absolute path, `../other`, and a malformed glob to `--include` and `--exclude`; verify each fails with `invalid-option`. | draft |

### :rcs:1.5 - Path and glob matching

Normalization and pattern-matching semantics used to evaluate workspace-relative paths against include and exclude rules.

| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.5-001 | Workspace-relative paths and filter rules must be normalized to POSIX `/` separators (stripping leading `./` and trailing `/`), with `.md` extensions matched case-insensitively and membership evaluated purely on normalized paths without `stat()`-ing rules or requiring target files to exist on disk (:rr:CLI-PRD-003/REQ-1.2-001, :rr:CLI-PRD-003/REQ-1.2-009). | Keeps matching deterministic across platforms and consistent between directory scans and in-memory or absent targets. | Pass `./docs/`, `docs/`, and `docs\spec.MD` (on Windows) and verify they match identically; target an absent `.md` path matching an inclusion rule and verify it passes membership. | draft |
| REQ-1.5-002 | A normalized non-glob rule `R` must match a normalized path `P` case-sensitively if and only if `R == "."`, `P == R`, or `P` starts with `R/` (:rr:CLI-PRD-003/REQ-1.2-003, :rr:CLI-PRD-003/REQ-1.2-004, :rr:CLI-PRD-003/REQ-1.2-006, :rr:CLI-PRD-003/REQ-1.2-007). | Enforces component-boundary matching so a prefix like `docs/spec` never accidentally matches `docs/specs/a.md`. | Include `docs/spec` and verify `docs/spec/a.md` matches while `docs/specs/a.md` and `Docs/spec/a.md` do not. | draft |
| REQ-1.5-003 | Glob rules must match case-sensitively against normalized workspace-relative paths, supporting at minimum `*` and `?` within a single path component and `**` as a full component matching zero or more components (:rr:CLI-PRD-003/REQ-1.2-005, :rr:CLI-PRD-003/REQ-1.2-008). | Gives callers predictable, standard glob behavior across nested directories. | Verify `docs/*.md` matches `docs/a.md` but not `docs/sub/a.md`, `docs/?.md` matches single-character names, and `docs/**/a.md` matches both `docs/a.md` and `docs/x/y/a.md`. | draft |

## Open Questions

- **Glob syntax and subtree matching (`REQ-1.5-003`, `REQ-1.4-007`):** Should the TRD pin an exact glob grammar (e.g., `globset` vs. strictly `*`, `?`, `**`) so "malformed glob syntax" is unambiguous, and should globs match ancestor directory prefixes (so `**/archive` matches `docs/archive/a.md`)?
- **Strict `m16t.toml` validation (`REQ-1.1-004`):** Should `m16t.toml` fail with `workspace-config` on unknown keys in `[workspace]` and on invalid `[workspace].includes`/`.excludes` entries (using the same validation rules as `REQ-1.4-007`), even when overridden by `--include` or `--exclude`?
- **Absolute direct targets inside the workspace (`REQ-1.1-005`, `REQ-1.4-004`):** Should an absolute document path pointing inside `--workspace` (e.g., `/repo/docs/spec.md` with `--workspace /repo`) be accepted and normalized to workspace-relative, or rejected with `invalid-path`?
- **Filter rule path edge cases (`REQ-1.4-007`, `REQ-1.5-001`):** Should filter rules reject any `..` path component (not just escaping `..`), normalize `.` and `./` to `.`, and normalize `\` to `/` on all platforms?
- **Built-in exclusions and symlink edge cases (`REQ-1.3-008`, `REQ-1.4-004`, `REQ-1.4-005`):** Confirm that built-in exclusions apply only to components beneath the workspace root (not workspace ancestors), that any symlink component along a target's relative path is excluded, that dangling symlinks inside the workspace fail with `outside-discovery` (unless their target escapes → `invalid-path`), and that non-existent escaping targets fail with `invalid-path`.
