---
id: MARKUP-PRD-003
type: prd
title: Frontmatters
version: 0.1.0
owner: markup-product
updated_at: 2026-12-12
status: draft
---

# Frontmatters

## Problem

Authors need to know which metadata identifies a traceability document, which values are accepted, and when metadata affects workspace relationships. They should be able to use unrelated Markdown metadata without changing the document's m16t identity.

## Users

- Specification and guideline authors who declare identity, ownership, lifecycle, and relationships.
- Reviewers and downstream product authors who need consistent validation of that metadata.

## In Scope

The supported frontmatter fields, required and optional values, accepted syntax, and effect on metadata and workspace eligibility. Scope is based on the [frontmatter reference](../../reference/frontmatter.md) and current Core behavior.

## Out of Scope

Document type purposes and body structure (see the [Documents PRD](004-documents.md)), core semantic concepts (see the [Semantic Model PRD](000-semantic-model.md)), body marker syntax and requirement/decision recognition (see the [Requirements PRD](001-requirements.md) and [Decisions PRD](002-decisions.md)), discovery configuration, CLI or LSP behavior, and rendering.

## Requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-001 | Core must read traceability frontmatter from a delimited opening block and accept only the supported metadata value forms. | The metadata boundary must be predictable without treating later Markdown or host-specific keys as m16t configuration. | should | Recognize an opening `---` on the first line and a closing `---` or `...`; diagnose an unclosed typed block.; Known scalar values and array items must be strings. Unquoted `true`, `false`, `null`, `~`, and bare integers or decimal numbers are not strings; a quoted version still has to pass its field-specific validation.; Accept inline list and block list syntax for known array fields; accept explicit `[]` as the empty relationship list, but reject an empty bare key. In typed documents, diagnose duplicate keys and unsupported anchor, alias, or tag syntax used at the start of a field value.; Ignore unknown host fields, including nested values that might otherwise appear to set `id` or `type`. An ordinary page without top-level `type` is not subject to the typed metadata schema. | draft |
| REQ-002 | Typed documents must declare all seven required scalar fields and satisfy their field-specific constraints. | Every typed document needs stable identity, classification, human ownership, and lifecycle metadata. | should | Omit each of `id`, `type`, `title`, `version`, `owner`, `updated_at`, and `status` in turn and expect a missing-field error for a document that opts into typed validation; omission of `type` itself leaves an ordinary page. Reject blank required values.; For `id`, accept nonempty ASCII alphanumeric groups separated by single hyphens or underscores, such as `guide-API_01`, with no required prefix. Reject empty groups, punctuation such as slashes, and whitespace. Compare IDs case-insensitively without changing authored spelling and diagnose duplicates.; `type` must be a supported value from :rr:MARKUP-PRD-004/REQ-001; normalize it to lowercase in parsed metadata without rewriting source. `title` and `owner` are nonblank strings. | draft |
| REQ-003 | Core must validate a typed document's version, update date, and lifecycle status. | Readers and workspace consumers need consistent revision labels and a clear distinction between active and terminal documents. | should | Accept `MAJOR.MINOR.PATCH` with three unsigned ASCII integer components and no leading zeros except `0`; reject `1.2`, `01.2.3`, prerelease suffixes, and build metadata.; Accept a valid `YYYY-MM-DD` or `YYYY-MM-DDTHH:MM:SS` with optional fractional digits and optional trailing `Z`. Reject invalid calendar and clock values and numeric timezone offsets.; Accept active statuses `draft`, `interview`, `drafting`, `in-review`, `review`, `ready`, `approved`, and `published`. Accept terminal statuses `superseded`, `deprecated`, and `rejected`. Reject unknown or uppercase status values.; A terminal document does not supply active targets but still participates in document ID uniqueness checks. | draft |
| REQ-004 | Core must support optional `depends_on`, `related_to`, and `supersedes` arrays of document IDs. | Metadata relationships should name documents independently of file paths and expose missing or ambiguous targets. | should | Omit a relationship or use `[]` for no targets. Otherwise require valid document IDs and resolve case-insensitively. Repeated values differing only in case are deduplicated within each field.; Reject self-relationships and diagnose unknown or ambiguous document IDs on active sources. A terminal document ID can still be recognized as a relationship target, for example as an older document in `supersedes`.; Represent `depends_on` and `supersedes` as directed relationships from source to target and `related_to` in both directions. Report cycles in the combined dependency and supersession relationships. | draft |
| REQ-005 | Core must treat `device` as an optional guideline-only applicability field. | A guideline can narrow its audience without requiring every global guideline to enumerate form factors. | should | In a `guide-eng` or `guide-design` document, omission means all devices. When present, require a nonempty array of distinct lowercase values drawn from `web`, `phone`, and `tablet`.; Accept `[web, phone]`; reject `[]`, `null`, `[Web]`, `[watch]`, or `[tablet, tablet]`. Reject `device` in other recognized typed documents. | draft |

## Acceptance Criteria

Use typed fixtures with each mandatory field individually missing or invalid, ordinary Markdown with unrelated metadata, both supported array layouts, and a workspace fixture with active, terminal, unknown, and duplicate targets. Check acceptance, normalized identity or applicability, and the corresponding diagnostics.

## Risks & Assumptions

- Frontmatter is a supported subset, not general YAML. The catalog owns recognized fields; extension metadata does not become m16t metadata.
- The reference illustrates fractional seconds with `.fff`; Core accepts any nonempty digit sequence after the decimal point. Its timestamp comparison normalization omits the fraction, so this document does not promise subsecond ordering.
- The reference's lifecycle summary should not be read as one uniqueness rule for every identity: document IDs and global term IDs include terminal sources, while requirement and decision code uniqueness is checked within each document.

## Open Questions

None.
