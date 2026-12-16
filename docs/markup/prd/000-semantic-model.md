---
id: MARKUP-PRD-000
type: prd
title: Semantic Model
version: 0.1.0
owner: markup-product
updated_at: 2026-12-15
status: draft
related_to:
  - MARKUP-PRD-001
  - MARKUP-PRD-002
  - MARKUP-PRD-003
  - MARKUP-PRD-004
---

# Semantic Model

## Problem

Plain Markdown gives authors headings, lists, tables, and prose, but no shared meaning for what different passages represent. Without clear semantic concepts—distinguishing obligations from decisions, reusable standards, domain vocabulary, structural groupings, and ordinary prose—readers and tools cannot reliably tell what a statement means, what scope its identity belongs to, or whether a citation points to the intended kind of thing.

## Users

- Specification and guideline authors who choose how to express obligations, choices, standards, domain terms, and groupings in their documents.
- Reviewers who evaluate whether statements, rationale, and citations are consistent and unambiguous.
- Downstream tool authors (CLI, language server, renderer) who rely on a shared conceptual model for validation, querying, and presentation.

## In Scope

The core semantic concepts of the m16t markup language: why traceable items are typed by meaning; the semantic definitions of requirements, decisions, rules, and terms; structural concepts (scoped sections, organizational sections, and ordinary Markdown); scope and identity rules (document-local vs. workspace-global, stability, uniqueness, active vs. terminal lifecycle, and typed vs. ordinary document eligibility); and the semantics of item references and document-level relationships.

## Out of Scope

Concrete marker syntax and field encoding, Markdown declaration layouts (see the [Requirements PRD](001-requirements.md) and [Decisions PRD](002-decisions.md)), frontmatter field schemas (see the [Frontmatters PRD](003-frontmatter.md)), individual document-type details (see the [Documents PRD](004-documents.md)), workspace graph serialization formats, CLI and LSP interfaces, and rendering.

## Requirements

### :rcs:1.0 - Semantic typing

This section explains why m16t classifies traceable items by semantic meaning rather than treating all tagged items as one generic kind.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.0-001 | m16t must distinguish traceable items by semantic type rather than treating all coded items as a single generic type. | Attaching a generic code to arbitrary text would let authors link passages together, but neither readers nor tools could tell what kind of statement an item represents. Distinct semantic types give each item a clear role in a specification, let teams apply different expectations to each kind, and allow tools to query, filter, and validate them meaningfully. | in-review |

### :rcs:1.1 - Traceable items

This section defines each distinct traceable item type in m16t and why keeping them separate matters.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.1-001 | m16t must recognize **requirements** as a distinct traceable item type. | A requirement means an obligation to satisfy (what must be built or true). Authors need to capture these obligations individually so teams can review, verify, and trace what is actually expected to be built or upheld. | in-review |
| REQ-1.1-002 | m16t must recognize **decisions** as a distinct traceable item type. | A decision means a choice made and why (a commitment among alternatives). A decision can shape future work and lead to one or more requirements, but the choice itself is not a requirement. Recording decisions as their own type preserves what was chosen and why without disguising past choices as requirements. | in-review |
| REQ-1.1-003 | m16t must recognize **rules** as a distinct traceable item type. | A rule means a standing standard or guideline (a reusable convention to follow). Engineering and design teams maintain conventions that apply across many documents and projects, and capturing them as rules keeps reusable guidance separate from feature-specific requirements and one-time decisions. | in-review |
| REQ-1.1-004 | m16t must recognize **terms** as a distinct traceable item type. | A term means a shared domain concept with a single canonical definition. Specifications and guides rely on consistent vocabulary across a project, and treating terms as their own type lets teams define a concept once and refer to it everywhere without mixing glossary definitions into requirements, decisions, or rules. | draft |

### :rcs:1.2 - Structural concepts

This section defines how traceable items are grouped inside a document and how traceable content stays separate from ordinary Markdown.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.2-001 | m16t must recognize **sections** as a structural concept for grouping related traceable items within a document. | Long specifications and guidelines become hard to scan when every requirement or rule sits in one flat list. Sections let authors organize related items under meaningful groupings while allowing tools to understand which items belong together. | draft |
| REQ-1.2-002 | m16t must distinguish **scoped sections**, whose items belong to and carry the section's scope as part of their identity, from **organizational sections**, which group items without coupling their identity to section placement. | In specifications such as PRDs, grouping requirements into numbered scopes helps readers tell which functional area each requirement belongs to. In reusable guidelines, however, authors reorganize sections frequently and need to move a rule between sections without breaking existing references to that rule. | draft |
| REQ-1.2-003 | m16t must allow organizational sections to nest hierarchically while preserving each section's relationship to its enclosing section. | Guidelines and living documentation naturally form multi-level topic trees (for example, testing rules grouped under API conventions). Supporting nested sections lets authors structure guidance naturally without flattening their hierarchy. | draft |
| REQ-1.2-004 | m16t must distinguish traceable content from ordinary Markdown prose, ordinary document structure, and literal examples. | Specifications mix traceable items with background context, ordinary headings, explanatory lists, comparison tables, and code examples. Keeping ordinary Markdown untracked lets authors write natural documents without accidentally declaring items or triggering broken-reference errors on examples. | draft |

### :rcs:1.3 - Scope and identity

This section defines how identities are scoped, kept stable, checked for uniqueness, and affected by document lifecycle and document kind.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.3-001 | m16t must give every traceable item a stable identity that persists across revisions to its wording or supporting content. | Authors routinely clarify phrasing, expand rationale, or refine details during review. Stable identity ensures that existing citations, review discussions, and traceability links remain attached to the same item as the document evolves. | draft |
| REQ-1.3-002 | m16t must treat requirements, decisions, rules, and sections as **document-local** in scope, identified uniquely within their declaring document and qualified by that document's identity across the workspace. | Authors should not have to coordinate short requirement, decision, or rule identifiers across every file in a repository. Document-local scope keeps identifiers concise inside a file while combining them with the document's identity keeps every item unambiguous across the workspace. | draft |
| REQ-1.3-003 | m16t must treat document identities and terms as **workspace-global** in scope, identified uniquely across all documents in a workspace. | Cross-document citations depend on each document having one unmistakable identity, and shared vocabulary loses its value if two files claim different canonical definitions for the same term. Workspace-global scope ensures every document and domain concept has a single canonical address. | draft |
| REQ-1.3-004 | m16t must enforce uniqueness within each concept's scope and report duplicate identities rather than silently choosing one. | Duplicate identities make citations, catalogs, and reviews ambiguous. Reporting collisions explicitly ensures authors resolve the conflict instead of letting tools guess which declaration was meant. | draft |
| REQ-1.3-005 | m16t must distinguish **active** documents from **terminal** (inactive) documents so terminal documents no longer supply active traceability targets while still reserving their workspace-global identities. | Teams archive superseded, deprecated, or rejected specifications for historical record. Excluding terminal documents from active targets prevents new work from accidentally relying on retired guidance, while reserving their identities prevents another document or term from silently reusing an old address. | draft |
| REQ-1.3-006 | m16t must allow workspace-global terms to be declared and referenced in ordinary Markdown documents as well as typed specification documents, while limiting requirements, decisions, and rules to typed documents. | Shared domain glossaries and conceptual guides often live in ordinary Markdown pages without specification lifecycle metadata. Allowing terms in ordinary pages lets teams maintain vocabulary wherever it naturally belongs, while keeping requirements, decisions, and rules tied to documents that carry explicit identity and ownership. | draft |

### :rcs:1.4 - References and relationships

This section defines what citations and document-level relationships mean semantically across the language.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.4-001 | m16t must recognize **references** as explicit citations from one passage to a traceable item, whether declared in the same document or in another document in the workspace. | Specifications, decisions, guidelines, and concepts constantly build on one another. Explicit citations let authors connect related work without duplicating statements, while allowing tools to verify links and trace impact across documents. | draft |
| REQ-1.4-002 | m16t must treat references as semantically typed so a reference resolves only to a declared item of a compatible semantic type. | Citing a decision is not the same as citing a requirement or a term. Enforcing semantic type compatibility catches mistakes where an identifier happens to exist under a different item kind instead of silently linking to the wrong kind of statement. | draft |
| REQ-1.4-003 | m16t must distinguish resolved references from missing targets and ambiguous targets, resolving a reference only when a single eligible declaration matches. | A citation that points nowhere or matches competing declarations cannot be trusted by reviewers or downstream tools. Distinguishing missing targets from ambiguity tells authors whether an item needs to be fixed or deduplicated instead of hiding the error. | draft |
| REQ-1.4-004 | m16t must recognize **document-level relationships**—specifically directed dependencies, directed supersession, and bidirectional relatedness—as distinct from item-level references. | Whole specifications depend on, replace, or relate to other specifications even before individual items cite one another. Modeling document-level relationships separately captures high-level architecture and lifecycle lineage—such as which newer spec replaces a retired one—without forcing artificial inline citations. | draft |

## Acceptance Criteria

- `REQ-1.0-001`: Given a document containing a requirement, a decision, and a rule, m16t preserves each item's distinct semantic type rather than collapsing them into one generic item type.
- `REQ-1.1-001`: Given a declared requirement, m16t classifies it as a requirement rather than a decision, rule, or term.
- `REQ-1.1-002`: Given a declared decision, m16t classifies it as a decision rather than a requirement, rule, or term.
- `REQ-1.1-003`: Given a declared rule, m16t classifies it as a rule rather than a requirement, decision, or term.
- `REQ-1.1-004`: Given a declared term, m16t classifies it as a term rather than a requirement, decision, or rule.
- `REQ-1.2-001`: Given traceable items grouped under distinct sections in a document, m16t associates each item with its enclosing section.
- `REQ-1.2-002`: Given items in a scoped section and a rule moved between two organizational sections, m16t ties the scoped items' identities to their section scope while preserving the moved rule's identity unchanged.
- `REQ-1.2-003`: Given a child organizational section nested inside a parent organizational section, m16t preserves the parent-child relationship between them.
- `REQ-1.2-004`: Given a document containing declared items alongside ordinary prose, ordinary headings/lists/tables, and literal examples inside code blocks or inline code, m16t recognizes only the declared traceable items and leaves ordinary Markdown and literal examples untracked.
- `REQ-1.3-001`: When an author revises the wording or supporting details of an existing traceable item without changing its identity, m16t recognizes it as the same item.
- `REQ-1.3-002`: Given two different typed documents that each declare an item with the same local identifier, m16t accepts both as distinct items qualified by their respective document identities.
- `REQ-1.3-003`: Given a workspace with typed documents and declared terms, m16t identifies each document and each term globally across the workspace without requiring a file path.
- `REQ-1.3-004`: Given duplicate local identities within the same document, duplicate document identities across the workspace, or duplicate term identities across the workspace, m16t reports each collision rather than silently picking one declaration.
- `REQ-1.3-005`: Given a terminal document whose identity or term collides with an active document, m16t still reports the uniqueness collision; given a reference targeting an active declaration vs. a declaration only in a terminal document, m16t does not treat the terminal document as an active target.
- `REQ-1.3-006`: Given an ordinary Markdown page without specification metadata, m16t recognizes term declarations and term references in it while refusing to treat requirement, decision, or rule declarations in it as valid typed declarations.
- `REQ-1.4-001`: Given a reference to a local item in the same document and a reference to an item in another document, m16t recognizes both as explicit citations identifying their respective targets.
- `REQ-1.4-002`: Given a reference of one semantic kind whose target identifier belongs only to a declaration of an incompatible semantic kind, m16t does not resolve it and reports a target mismatch/missing target.
- `REQ-1.4-003`: Given a reference with one matching eligible declaration, m16t resolves it; given zero matching declarations, m16t leaves it unresolved and reports a missing target; given multiple matching declarations, m16t leaves it unresolved and reports ambiguity.
- `REQ-1.4-004`: Given a document declaring a dependency, a supersession, and a relatedness link to other documents, m16t represents dependency and supersession as directed relationships and relatedness as bidirectional, distinct from inline item references.

## Risks & Assumptions

- This document defines conceptual meaning and scope boundaries; concrete syntax, declaration forms, and document-type rules are specified in sibling PRDs and TRDs.
- A requirement, decision, rule, or term is identified by its declared semantic identity rather than by file paths, heading titles, or prose wording.

## Open Questions

- Should **requirements** and **rules** have strictly separate reference types, or should they share a single reference family (as in the current implementation) where compatibility is distinguished by the target document's type?
