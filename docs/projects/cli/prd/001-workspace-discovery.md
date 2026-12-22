---
id: CLI-PRD-001
type: prd
title: Workspace selection and Markdown discovery
version: 0.1.0
owner: m16t-cli
updated_at: 2026-12-22
status: draft
---

# Workspace selection and Markdown discovery

## Problem

Today, callers can choose a workspace with `--root`, but discovery settings
come from that workspace's `m16t.toml`. An embedding tool may already know
which paths to scan and need to supply that choice for one command without
writing configuration. m16t needs generic workspace paths and discovery
patterns; it does not need to read the embedding tool's configuration.

## Requirements

Selecting a workspace determines where configuration, discovery, and relative
document paths are resolved. Discovery filters determine which Markdown files
inside that workspace are indexed. These rules apply to commands that load a
workspace, including queries, validation, and structured writes.

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-001 | Select the workspace with `--workspace <DIR>`, defaulting to the current working directory. | Callers can work on a repository from a different directory. | must | Configuration is read from the selected workspace and discovery and relative document paths use that same base. With no flag, the current directory is used. | draft |
| REQ-002 | Accept repeatable `--include <PATH_OR_PATTERN>` and `--exclude <PATH_OR_PATTERN>`, resolved relative to the workspace with the existing discovery matching rules. | Callers can choose specific Markdown paths and omit irrelevant content. | must | Repeated includes are combined, repeated excludes are combined, and an excluded path is skipped even if it matches an include. Built-in exclusions still apply. | draft |
| REQ-003 | Resolve each discovery list independently for one invocation. | Callers can change one list without changing the other or writing configuration. | must | Each supplied flag replaces its corresponding configured list. Each omitted flag retains that list from `m16t.toml`, or its existing default if unset. Config-only invocations behave as before; neither the flags nor their defaults change the configuration file or existing mutation safeguards. | draft |
| REQ-004 | Replace `--root <DIR>` with `--workspace <DIR>` without an alias. | A single flag names the workspace consistently. | must | When implemented, CLI help lists `--workspace` and not `--root`; CLI tests confirm `--root` is rejected. Callers passing `--root` must migrate to `--workspace`. | draft |

With neither list configured nor supplied, the scan covers the workspace
subject to its built-in exclusions. For example, an invocation with only
`--exclude` replaces configured excludes but still uses configured includes.
The same applies in reverse for `--include`.

## Intended usage

After implementation, this can be run from any working directory:

```sh
m16t validate --workspace /path/to/repo --include . \
  --exclude 'docs/tasks/**' \
  --exclude 'packages/ts.pi.ext.speckit/templates/**' --json
```

The workspace is `/path/to/repo`. Discovery starts with its included Markdown
files and skips both excluded directories even though they are under `.`.
These flags do not create or edit `m16t.toml`.
