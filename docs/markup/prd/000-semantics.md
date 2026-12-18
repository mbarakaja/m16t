---
id: MARKUP-PRD-000
type: prd
title: Semantics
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

# Semantics

## Context

In a markup language, **semantics** is the meaning and role of a piece of content—what it *is*—rather than how it looks or is formatted on the page.

In HTML and Markdown, elements such as headings, lists, tables, and paragraphs are not merely visual formatting; they carry structural meaning that tells readers and tools what role each block plays (a title, a group of items, tabular data, or prose), independently of how it is styled or rendered.

## Problem

Standard Markdown stops at document structure. Authors have no explicit way to declare that a passage is a requirement, a decision, a rule, or a term, or to separate those items from ordinary prose. Without explicit declarations, static tools cannot deterministically extract, validate, or trace specification content, and AI agents are forced to guess intent from wording and layout.

## Users

- **Authors** who write specifications and guidelines and want to explicitly declare what different passages represent without leaving Markdown.
- **Readers and reviewers** who need to tell what each part of a document means—and what is binding versus ordinary prose—without guessing from wording or layout.
- **Static tools and their builders** (such as validators, editors, and renderers) that rely on deterministic extraction to check, index, trace, and present specification content.
- **AI agents** that read and work from specifications and benefit from explicit meaning rather than inferring intent from prose and layout.

## In Scope

This document defines the **semantic concepts** that m16t must recognize in Markdown documents:

- Why m16t distinguishes content by explicit semantic meaning rather than generic tags or document structure alone.
- Which specification concepts m16t recognizes as distinct semantic types, and what each concept means.
- The conceptual boundary between semantic content and ordinary Markdown.

## Out of Scope

This document explicitly does **not** cover:

- **Authoring forms and item-specific rules** — how or where items are declared, optional fields, and item-level validation (see the [Requirements PRD](001-requirements.md) and [Decisions PRD](002-decisions.md)).
- **Document metadata and document types** — frontmatter fields, lifecycle states, and document-type rules (see the [Frontmatters PRD](003-frontmatter.md) and [Documents PRD](004-documents.md)).
- **Concrete syntax and parsing** — exact marker tokens, identifier formats, and grammar rules.
- **Downstream tooling and outputs** — workspace graph representation, CLI and LSP behavior, and rendering.

## Terms

### :td:m16t.markup.semantic-element Semantic element

A part of a Markdown document that carries explicit specification meaning (such as a :tr:m16t.markup.requirement, a :tr:m16t.markup.decision, a rule, or a reference), independently of how it is laid out or styled.

### :td:m16t.markup.marker Marker

A lightweight syntax token written in Markdown to declare or cite a :tr:m16t.markup.semantic-element, much like `#` marks a heading or `-` marks a list item in standard Markdown.

## Requirements

### :rcs:1.0 - Semantic typing

This section explains why m16t classifies traceable items by semantic meaning rather than treating all tagged items as one generic kind.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.0-001 | m16t must distinguish traceable items by semantic type rather than treating all coded items as a single generic type. | Attaching a generic code to arbitrary text would let authors link passages together, but neither readers nor tools could tell what kind of statement an item represents.<br><br>Distinct semantic types give every declared :tr:m16t.markup.semantic-element a clear role (such as a :tr:m16t.markup.requirement, a :tr:m16t.markup.decision, a rule, or an open question), let teams apply different expectations to each kind, and allow tools to query, filter, and validate them meaningfully.<br><br>For example, in HTML, using generic `<div>` tags with IDs lets you target elements, whereas semantic elements such as `<header>`, `<nav>`, and `<table>` make each element's role explicit to readers and tools. | accepted |

### :rcs:1.1 - Semantic elements

This section defines each distinct :tr:m16t.markup.semantic-element that m16t must support and why keeping them separate matters.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.1-001 | m16t must recognize **requirements** as a distinct :tr:m16t.markup.semantic-element. | A :tr:m16t.markup.requirement means an obligation to satisfy (what must be built or true). Authors need to capture these obligations individually so teams can review, verify, and trace what is actually expected to be built or upheld. | in-review |
| REQ-1.1-002 | m16t must recognize **decisions** as a distinct :tr:m16t.markup.semantic-element. | A :tr:m16t.markup.decision means a choice made and why (a commitment among alternatives). A decision can shape future work and lead to one or more requirements, but the choice itself is not a requirement. Recording decisions as their own type preserves what was chosen and why without disguising past choices as requirements. | in-review |
| REQ-1.1-003 | m16t must recognize **rules** as a distinct :tr:m16t.markup.semantic-element. | A rule means a standing standard or guideline (a reusable convention to follow). Engineering and design teams maintain conventions that apply across many documents and projects, and capturing them as rules keeps reusable guidance separate from feature-specific requirements and one-time decisions. | in-review |
| REQ-1.1-004 | m16t must recognize **global terms** as a distinct :tr:m16t.markup.semantic-element. | A global term means a shared domain concept with a single canonical definition across a workspace. Specifications and guides rely on consistent vocabulary across a project, and treating terms as their own element lets teams define a concept once and cite it everywhere without mixing glossary definitions into requirements, decisions, or rules. | in-review |
| REQ-1.1-005 | m16t must recognize **scope boundaries** (distinguishing **in-scope** from **out-of-scope** statements) as distinct semantic elements. | Specifications define not only what will be built, but also what is intentionally excluded. Recognizing in-scope and out-of-scope statements explicitly lets reviewers, static tools, and AI agents tell what falls inside or outside a specification without guessing from prose. | in-review |
| REQ-1.1-006 | m16t must recognize **open questions** as a distinct :tr:m16t.markup.semantic-element. | Specifications naturally carry unresolved questions while work is in progress. Treating open questions as their own element lets teams, static tools, and AI agents track unresolved blockers deterministically instead of missing them in prose or mistaking them for settled requirements or decisions. | in-review |

### :rcs:1.2 - Structural concepts

This section defines how semantic elements are grouped conceptually and how semantic content stays separate from ordinary Markdown.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.2-001 | m16t must recognize **sections** as a structural concept for grouping related semantic elements within a document. | Long sets of semantic elements—whether written in tables, lists, headings, or paragraphs—are hard to organize and scan.<br><br>Grouping related elements into sections makes large specifications easier to navigate, helps authors see what is already covered so they avoid adding duplicate items by mistake, and lets static tools and AI agents pull or work with an entire related set of items together. | in-review |
| REQ-1.2-002 | m16t must distinguish **scoped sections**, whose items belong to and carry the section's scope as part of their identity, from **organizational sections**, which group items without coupling their identity to section placement. | In specifications such as PRDs, grouping requirements into numbered scopes helps readers tell which functional area each requirement belongs to. In reusable guidelines, however, authors reorganize sections frequently and need to move a rule between sections without breaking existing references to that rule. | in-review |
| REQ-1.2-003 | m16t must distinguish traceable content from ordinary Markdown prose, ordinary document structure, and literal examples. | Specifications mix traceable items with background context, ordinary headings, explanatory lists, comparison tables, and code examples. Keeping ordinary Markdown untracked lets authors write natural documents without accidentally declaring items or triggering broken-reference errors on examples. | in-review |

### :rcs:1.3 - Scope and identity

This section defines what identity and scope mean across the language.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.3-001 | m16t must give every traceable item a stable identity that persists across revisions to its wording or supporting content. | Authors routinely clarify phrasing, expand rationale, or refine details during review. Stable identity ensures that existing citations, review discussions, and traceability links remain attached to the same item as the document evolves. | in-review |
| REQ-1.3-002 | m16t must treat requirements, decisions, rules, and sections as **document-local** in scope, identified uniquely within their declaring document and qualified by that document's identity across the workspace. | Authors should not have to coordinate short requirement, decision, or rule identifiers across every file in a repository. Document-local scope keeps identifiers concise inside a file while combining them with the document's identity keeps every item unambiguous across the workspace. | in-review |
| REQ-1.3-003 | m16t must treat document identities and terms as **workspace-global** in scope, identified uniquely across all documents in a workspace. | Cross-document citations depend on each document having one unmistakable identity, and shared vocabulary loses its value if two files claim different canonical definitions for the same term. Workspace-global scope ensures every document and domain concept has a single canonical address. | in-review |

### :rcs:1.4 - References

This section defines what explicit citations mean semantically across the language.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.4-001 | m16t must recognize **references** as explicit citations from one passage to a traceable item, whether declared in the same document or in another document in the workspace. | Specifications, decisions, guidelines, and concepts constantly build on one another. Explicit citations let authors connect related work without duplicating statements, while allowing tools to verify links and trace impact across documents. | in-review |
| REQ-1.4-002 | m16t must treat references as semantically typed so a reference resolves only to a declared item of a compatible semantic type. | Citing a decision is not the same as citing a requirement or a term. Enforcing semantic type compatibility catches mistakes where an identifier happens to exist under a different item kind instead of silently linking to the wrong kind of statement. | in-review |

## Acceptance Criteria

- `REQ-1.0-001`: Given a document containing a requirement, a decision, and a rule, m16t preserves each item's distinct semantic type rather than collapsing them into one generic item type.
- `REQ-1.1-001`: Given a declared requirement, m16t classifies it as a requirement rather than another semantic element.
- `REQ-1.1-002`: Given a declared decision, m16t classifies it as a decision rather than another semantic element.
- `REQ-1.1-003`: Given a declared rule, m16t classifies it as a rule rather than another semantic element.
- `REQ-1.1-004`: Given a declared global term, m16t classifies it as a global term rather than another semantic element.
- `REQ-1.1-005`: Given a document containing in-scope statements, out-of-scope statements, and ordinary prose, m16t distinguishes in-scope statements from out-of-scope statements and from ordinary prose.
- `REQ-1.1-006`: Given a declared open question alongside ordinary prose and requirements, m16t classifies it as an open question rather than ordinary prose or another semantic element.
- `REQ-1.2-001`: Given semantic elements grouped under distinct sections in a document, m16t associates each element with its enclosing section.
- `REQ-1.2-002`: Given items in a scoped section and a rule moved between two organizational sections, m16t ties the scoped items' identities to their section scope while preserving the moved rule's identity unchanged.
- `REQ-1.2-003`: Given a document containing declared items alongside ordinary prose, ordinary headings/lists/tables, and literal examples inside code blocks or inline code, m16t recognizes only the declared traceable items and leaves ordinary Markdown and literal examples untracked.
- `REQ-1.3-001`: When an author revises the wording or supporting details of an existing traceable item without changing its identity, m16t recognizes it as the same item.
- `REQ-1.3-002`: Given two different typed documents that each declare an item with the same local identifier, m16t accepts both as distinct items qualified by their respective document identities.
- `REQ-1.3-003`: Given a workspace with typed documents and declared terms, m16t identifies each document and each term globally across the workspace without requiring a file path.
- `REQ-1.4-001`: Given a reference to a local item in the same document and a reference to an item in another document, m16t recognizes both as explicit citations identifying their respective targets.
- `REQ-1.4-002`: Given a reference of one semantic kind whose target identifier belongs only to a declaration of an incompatible semantic kind, m16t does not resolve it and reports a target mismatch/missing target.

## Risks & Assumptions

- This document defines conceptual meaning and semantic distinctions; concrete syntax, declaration forms, and document-type rules are specified in sibling PRDs and TRDs.
- **Scope boundaries** (`REQ-1.1-005`) and **open questions** (`REQ-1.1-006`) are intentional target concepts not yet implemented in `m16t-core`.
- A requirement, decision, rule, or global term is identified by its declared semantic identity rather than by file paths, heading titles, or prose wording.

## Open Questions

- Should **requirements** and **rules** have strictly separate reference types, or should they share a single reference family (as in the current implementation) where compatibility is distinguished by the target document's type?
