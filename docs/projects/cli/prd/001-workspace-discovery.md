---
id: CLI-PRD-003
type: prd
title: CLI capabilities and behavior
version: 0.1.0
owner: cli-product
updated_at: 2026-12-22
status: draft
---

# CLI capabilities and behavior

## Problem

Teams need to validate Markdown specs, trace relationships across documents, and update structured content both on demand and in automated workflows. A command-line tool lets them perform the same operations locally and in CI without relying on an editor or a published docs site.

## Users

- CLI users who work across projects or need to narrow a scan to Markdown relevant to a task.
- Automation and integration authors who select a project and its managed document scope for each run without editing project files.
- AI agents that need to validate specs, follow relationships across documents, or make structured updates within the scope of an assigned task.

## In Scope

- The capabilities and observable behavior of the m16t CLI for people, automation, and AI agents.
- Workspace selection, defining which Markdown documents are managed, and inspecting, validating, and updating those specifications.

## Out of Scope

- Command and option names, invocation syntax, and how the CLI exposes each capability. The TRD maps those interface choices to these requirements.
- Internal implementation and the interfaces of other m16t tools or integrations.

## Concepts

### :td:m16t.cli.workspace Workspace

A workspace is the base directory for a body of Markdown specifications and its project settings. Relative document paths are interpreted from that directory.

## Requirements

### :rcs:1.1 - Workspace
| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.1-001 | The CLI must let callers explicitly select a :tr:m16t.cli.workspace independently of their current working directory. | Callers can operate on another project without changing directories. | Start in directory A, explicitly select B, and verify a workspace-wide operation discovers a spec unique to B and not a spec unique to A. | in-review |
| REQ-1.1-002 | When callers do not select a workspace, the CLI must use the current working directory as the workspace. | Callers working in a project should not have to select it on every run. | Run the same workspace-wide operation from A and B without selecting a workspace. Verify each run discovers only the spec unique to its current directory. | in-review |
| REQ-1.1-003 | The CLI must use the selected workspace as the base for project settings and relative document paths, regardless of the current working directory. | An operation must not mix the selected project’s documents or settings with those of the directory it was run from. | Give A and B different project settings and different documents at the same relative path. Start in A and select B. Verify that the CLI uses B’s settings and resolves the relative path to B’s document. | in-review |
| REQ-1.1-004 | The CLI must reject document paths that resolve outside the selected workspace. | Callers—including automation and AI agents—rely on the workspace as a strict boundary so operations cannot accidentally inspect or modify files from another project. | Select workspace B and target a document in sibling directory A using a relative path with `..` and an absolute path. Verify the CLI rejects both without reading or modifying the target. | in-review |

### :rcs:1.2 - Managed documents

In this section, *document* refers to a Markdown file in the workspace.

| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.2-001 | The CLI must manage only Markdown files and ignore non-Markdown files, even when they match an inclusion rule. | Workspaces contain source code, configuration, and assets alongside specifications that m16t should not parse or report on. | Place a Markdown file and a non-Markdown file in an included directory and target both with an inclusion glob. Verify only the Markdown file is managed. | draft |
| REQ-1.2-002 | Without inclusion rules, all workspace documents are managed unless excluded. Without exclusion rules, only built-in exclusions apply. | A workspace can be managed without explicit rules. | Run without configured or run-specific rules. Verify that documents in the workspace and its subdirectories are managed, while built-in exclusions still apply. | draft |
| REQ-1.2-003 | The CLI must support including documents from one or more workspace-relative directories and their subdirectories. | Directories can be included without listing every document. | Include two directories. Verify that documents in both, including nested documents, are managed and that documents outside both are not. | draft |
| REQ-1.2-004 | The CLI must support including individual documents by workspace-relative path. | A single document can be included without selecting its directory. | Include one document by path. Verify that it is managed and that an unlisted document in the same directory is not. | draft |
| REQ-1.2-005 | The CLI must support including documents that match workspace-relative globs. | A pattern can include related documents across multiple directories. | Include a glob that matches documents in two directories. Verify that matching documents are managed and nonmatching documents are not. | draft |
| REQ-1.2-006 | The CLI must support excluding documents in one or more workspace-relative directories and their subdirectories. | A whole directory can be excluded without listing its documents. | Exclude two directories. Verify that documents in both, including nested documents, are not managed and that a document outside both remains managed. | draft |
| REQ-1.2-007 | The CLI must support excluding individual documents by workspace-relative path. | One document can be excluded without excluding its directory. | Exclude one document by path. Verify that it is not managed and that another document in the same directory remains managed. | draft |
| REQ-1.2-008 | The CLI must support excluding documents that match workspace-relative globs. | A pattern can exclude related documents across multiple directories. | Apply an exclusion glob to an otherwise included set. Verify matching documents are excluded and nonmatching documents remain managed. | draft |
| REQ-1.2-009 | Callers must be able to combine directories, individual paths, and globs in the same inclusion or exclusion list; a document matches the list if it matches any rule in it. | Real workspaces rarely fit one pattern—teams often include a specs folder alongside a specific top-level file or pattern, or exclude a folder alongside a specific file. | Configure an inclusion list with a directory and an individual file outside it, and an exclusion list with a directory and a glob. Verify documents matching any inclusion (and no exclusion) are managed. | draft |
| REQ-1.2-010 | Exclusions must take precedence over inclusions. | Callers need to include broad directories or patterns while carving out templates, drafts, or scratch notes. | Apply an inclusion and an exclusion to the same document. Verify that it is not managed. | draft |
| REQ-1.2-011 | Built-in exclusions must apply even when a document is explicitly included. | Prevents broad or mistaken inclusion rules from pulling VCS metadata, dependencies, or build artifacts into the managed set. | Explicitly include a document subject to a built-in exclusion. Verify that it is not managed. | draft |
| REQ-1.2-012 | Inclusions and exclusions supplied for a run must each replace only their matching workspace settings. A list without an override keeps its configured rules. | Callers can narrow a scan or add a one-off exclusion without repeating the project's other configured rules. | With both inclusions and exclusions configured, override each separately. Verify that the list without an override still uses its configured rules. | draft |
| REQ-1.2-013 | Selecting a workspace or overriding its managed document rules for one run must not create or modify project configuration. | A one-run choice must not change future runs. | Run an operation with an explicit workspace and run-specific rule overrides in a project with a configuration file and in one without. Verify the existing file is unchanged and no new file is created. | draft |
| REQ-1.2-014 | Workspace-wide operations must only operate on managed documents and ignore unmanaged ones. | Excluded files such as templates or notes should not show up in queries or trigger validation errors. | With one managed spec and one excluded spec, run workspace lookup and validation. Verify only the managed spec is included. | draft |
| REQ-1.2-015 | Operations targeting a specific document must fail if that document is not managed. | Callers and AI agents should not be able to validate or edit a file excluded by the workspace rules. | Directly target an excluded spec with single-document validation and a structured update. Verify both fail without modifying the file. | draft |

## Risks & Assumptions

None identified.

## Open Questions

None.
