---
id: CLI-PRD-001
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

### :rcs:1.1 - Workspace selection and managed documents
| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.1-001 | The CLI must let callers choose a :tr:m16t.cli.workspace independently of their current working directory. If they do not select a workspace, use the current working directory. The workspace is the base for project settings, document discovery, and relative document paths. | Callers can work on a project without changing directories. | From directory A, select workspace B and verify its settings and documents are used and relative paths resolve there. Without a selection, verify the same checks resolve from A. | draft |
| REQ-1.1-002 | The CLI must let callers define the Markdown documents managed in a workspace using one or more inclusion paths or patterns relative to that workspace. A document matching any inclusion is managed unless excluded. | A single workspace may contain specs alongside Markdown that m16t should not manage. | Define two non-overlapping inclusions. Verify both sets are managed and an unrelated workspace document is outside the managed set. | draft |
| REQ-1.1-003 | The CLI must let callers remove Markdown documents from the workspace’s managed set using one or more exclusion paths or patterns relative to that workspace. | Workspace content such as templates and task notes can remain in the project without being managed by m16t. | Exclude two non-overlapping sets from otherwise included documents. Verify neither set is managed and an included, non-excluded document remains managed. | draft |
| REQ-1.1-004 | For each run, the CLI must derive the managed document set from the workspace’s configured inclusion and exclusion rules. A run-specific inclusion or exclusion replaces only the corresponding configured rules for that run. With no inclusion rules, all Markdown in the workspace is eligible; with no exclusion rules, only built-in exclusions apply. | Callers can adjust which documents are managed for one run without redefining the project’s defaults. | With both rules configured, override each independently and verify the other still applies. With no configured or run-specific rules, verify every workspace Markdown document not covered by a built-in exclusion is managed. | draft |
| REQ-1.1-005 | A document excluded by a configured, run-specific, or built-in rule must not be managed, even if it matches an inclusion. | Broad inclusions must not override the boundary set by exclusions. | Verify a document that matches both an inclusion and an exclusion is outside the managed set. Verify a built-in exclusion still applies when the document is explicitly included. | draft |
| REQ-1.1-006 | All CLI operations that use a workspace must respect the same managed document set. Lookup and validation must not treat unmanaged documents as workspace specs, and structured updates must not target documents outside the managed scope. | Inclusion and exclusion define what m16t manages in a workspace, not a filter that each operation interprets independently. | With one managed and one excluded spec, verify lookup does not return declarations from the excluded spec, workspace validation does not validate it, and a structured update targeting it is rejected. | draft |
| REQ-1.1-007 | Selecting a workspace or overriding its managed document rules for one run must not create or modify project configuration. | One run must not affect later runs or other callers. | Run with explicit workspace and document rules in one project with configuration and one without; verify the existing file is unchanged and no new file is created. | draft |
| REQ-1.1-008 | Being in the managed document set must not bypass structured update validation or authorization. | A document can be managed without being writable by every caller. | Attempt an invalid update and an unauthorized update on a managed document; verify both are rejected. | draft |

### :rcs:1.2 - Specification operations
| :rt:Code | Requirement | Reasoning | Acceptance criteria | Status |
| --- | --- | --- | --- | --- |
| REQ-1.2-001 | The CLI must let callers look up declarations and trace relationships across Markdown specs. | Callers need to see how specifications relate without manually following references across files. | Look up a product requirement linked to a technical decision in another document and verify the relationship is reported. | draft |
| REQ-1.2-002 | The CLI must report specification errors, including duplicate identifiers and broken references, in the managed document set. | Callers need to catch errors before relying on or publishing a specification. | Check a workspace containing a duplicate identifier and an unresolved reference and verify both are reported. | draft |
| REQ-1.2-003 | The CLI must let callers make validated updates to structured content in Markdown specifications. | People and agents need to update specs without introducing invalid structured content. | Submit a valid update to a requirement and verify the document reflects the change. | draft |

## Risks & Assumptions

None identified.

## Open Questions

None.
