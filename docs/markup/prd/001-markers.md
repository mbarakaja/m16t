---
id: MARKUP-PRD-001
type: prd
title: Markers
version: 0.1.0
owner: markup-product
updated_at: 2026-12-12
status: draft
---

# Markers

## Problem

Authors need to express requirements in the Markdown layout that fits their work, record decisions, and cite either without repeating it. Reviewers need to tell what is required or decided, why it matters, and whether a citation points to the intended item.

## Users

- Specification authors who write requirements, record decisions, and cite both in their documents.
- Reviewers who compare statements, evaluate reasoning, and check that references point to the right items.

## In Scope

Distinguishing requirements, decisions, and rules as distinct semantic traceable item types; recognizing requirements declared in Markdown headings, tables, list items, and paragraphs, identifying their required statement and any reasoning or status provided, preserving their identity across revisions, and reporting duplicate identities; recognizing decisions declared in Markdown headings, tables, list items, and paragraphs, identifying their required outcome and any rationale or status provided, preserving their identity across revisions, and reporting duplicate identities; recognizing requirement and decision references to the same document or another file, verifying that their targets exist, and resolving each reference only when a single matching declaration of the right kind exists.

## Out of Scope

Exact marker syntax and field encoding, other requirement declaration forms, document-type and frontmatter rules, implementation, CLI and LSP interfaces, and rendering.

## Requirements

### :rcs:1.0 - Traceable items

This section defines the distinct kinds of traceable items m16t recognizes, their semantic meaning, and why they are separated instead of using a single generic way to tag text with a code.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.0-001 | m16t must distinguish traceable items by semantic type rather than treating all coded items as a single generic type. | Attaching a generic code to arbitrary text would let authors link passages together, but neither readers nor tools could tell what kind of statement an item represents. Distinct semantic types give each item a clear role in a specification, let teams apply different expectations to each kind, and allow tools to query, filter, and validate them meaningfully. | in-review |
| REQ-1.0-002 | m16t must recognize **requirements** as a distinct traceable item type. | A requirement means an obligation to satisfy (what must be built or true). Authors need to capture these obligations individually so teams can review, verify, and trace what is actually expected to be built or upheld. | in-review |
| REQ-1.0-003 | m16t must recognize **decisions** as a distinct traceable item type. | A decision means a choice made and why (a commitment among alternatives). A decision can shape future work and lead to one or more requirements, but the choice itself is not a requirement. Recording decisions as their own type preserves what was chosen and why without disguising past choices as requirements. | in-review |
| REQ-1.0-004 | m16t must recognize **rules** as a distinct traceable item type. | A rule means a standing standard or guideline (a reusable convention to follow). Engineering and design teams maintain conventions that apply across many documents and projects, and capturing them as rules keeps reusable guidance separate from feature-specific requirements and one-time decisions. | in-review |

### :rcs:1.1 - Requirement declarations

This section describes where authors can declare requirements and what information m16t recognizes in each declaration.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.1-001 | m16t must recognize requirements declared in **Markdown headings**. | A complex requirement can be hard to fit into a table row, list item, or single paragraph. Giving it its own Markdown section lets authors keep the statement, reasoning, examples, and supporting details together, including additional lists or tables. The headings make it clear where the requirement starts and ends. | accepted |
| REQ-1.1-002 | m16t must distinguish headings that declare requirements from ordinary Markdown headings. | A document can contain both ordinary headings and headings that declare requirements (see :rr:REQ-1.1-001). Authors need to be able to use both without ordinary headings being treated as requirements. | in-review |
| REQ-1.1-003 | m16t must recognize requirements declared in **Markdown lists**. | A list is a simple way to write several requirements when each fits in a short item or when the details are still taking shape. Authors can capture them without setting up a table or creating a separate section for each one. | accepted |
| REQ-1.1-004 | m16t must distinguish list items that declare requirements from ordinary Markdown list items. | Authors can use list items for examples or notes alongside requirement declarations (see :rr:REQ-1.1-003) without those items being treated as requirements. | in-review |
| REQ-1.1-005 | m16t must recognize requirements declared in **Markdown tables**. | A table helps authors group related requirements in one place. Each row holds one requirement, and the columns explain what each cell means. | accepted |
| REQ-1.1-006 | m16t must distinguish tables that declare requirements from ordinary Markdown tables. | Authors can use tables for examples, comparisons, or data without those tables being treated as requirement declarations (see :rr:REQ-1.1-005). | in-review |
| REQ-1.1-007 | m16t must recognize requirements declared in **Markdown paragraphs**. | In a document written mainly as prose, authors can choose which paragraphs declare requirements without changing how the document is organized. This keeps each requirement next to the context that explains it. | accepted |
| REQ-1.1-008 | m16t must distinguish paragraphs that declare requirements from ordinary Markdown paragraphs. | A document can contain many paragraphs, but only some are meant to declare requirements (see :rr:REQ-1.1-007). Other paragraphs may provide background, examples, or context. Authors need to be able to use both in the same document without m16t treating ordinary prose as a requirement. | in-review |
| REQ-1.1-009 | m16t must recognize the statement of a declared requirement and treat a declaration without a statement as invalid. | Without a statement, authors and reviewers cannot tell what is required. | in-review |
| REQ-1.1-010 | m16t must recognize reasoning separately from the statement when provided and must not reject a declaration solely because reasoning is omitted. | Not every requirement needs a separate explanation. An author might leave out the reasoning because:<br><br>• The author or team doesn’t require it by convention.<br>• The context already makes it clear why the requirement exists.<br>• The author wants to record what’s needed now and explain why later.<br><br>Making reasoning optional gives authors flexibility. Authors and teams that want to require it can still enforce that rule in their own review process. | in-review |
| REQ-1.1-011 | m16t must recognize a requirement’s status when provided and leave it unset when omitted, without rejecting the declaration on that basis. | Not every requirement needs its own status. An author might leave it out because:<br><br>• The team reviews and approves the document as a whole, so a single document status is enough.<br>• The author wants to record the requirement now and assign a status later.<br><br>Making per-requirement status optional gives authors and teams flexibility. Teams that need a status for every requirement can still require one by their own conventions. | in-review |
| REQ-1.1-012 | m16t must preserve a requirement’s identity across revisions to its content. | Authors need a consistent catalog over time. They may clarify a requirement’s wording, refine its scope, or incorporate feedback without intending to create a new requirement. Preserving its identity keeps existing references and review discussions tied to the same requirement as it evolves. | in-review |
| REQ-1.1-013 | m16t must report when multiple requirements declared in the same document share the same identity. | Authors and reviewers need every requirement in a document to be unambiguously identifiable. Allowing duplicate identities makes catalog entries, review discussions, and references ambiguous. | draft |

### :rcs:1.2 - Requirement references

This section describes how m16t recognizes references to requirements in the same document or another file, distinguishes them from ordinary mentions, verifies that referenced requirements exist, and resolves them unambiguously.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.2-001 | m16t must recognize references to requirements declared locally in the same document. | Requirements within a document often relate to, depend on, or build on one another. Recognizing these references lets authors cite another requirement in the same document instead of repeating it, while allowing m16t to track those connections as the document evolves. | in-review |
| REQ-1.2-002 | m16t must recognize references to requirements declared externally in another document. | Specifications often depend on requirements maintained in other documents. Recognizing external references lets authors cite those requirements without copying them, while allowing m16t to trace relationships across documents. | in-review |
| REQ-1.2-003 | m16t must distinguish requirement references from ordinary mentions of a requirement and from literal examples (such as code blocks or inline code). | Authors need to discuss a requirement by name or code—or show reference examples—without turning ordinary prose or literal examples into citations or triggering missing-target reports. | in-review |
| REQ-1.2-004 | m16t must verify that a referenced requirement exists and report when the target is missing. | Authors and reviewers need to know when a citation points to a requirement that was never declared, mistyped, removed, or points to a different item type, so broken references can be fixed instead of going unnoticed. | in-review |
| REQ-1.2-005 | m16t must resolve a requirement reference only when a single matching requirement declaration exists, and leave it unresolved while reporting ambiguity when multiple match. | Authors and reviewers need every citation to lead to one clear obligation. Guessing among competing declarations would silently hide an error instead of letting authors fix the ambiguity. | draft |

### :rcs:1.3 - Decision declarations

This section describes where authors can declare decisions and what information m16t recognizes in each declaration.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.3-001 | m16t must recognize decisions declared in **Markdown headings**. | A major product or architectural decision often needs context, alternatives considered, trade-offs, and consequences explained underneath it. Giving it its own Markdown section lets authors keep all of that supporting detail together, including lists or comparison tables, with clear boundaries. | draft |
| REQ-1.3-002 | m16t must distinguish headings that declare decisions from ordinary Markdown headings. | A document such as an ADR or PRD contains ordinary headings for context, background, or consequences alongside headings that declare decisions (see :rr:REQ-1.3-001). Authors need to use both without ordinary headings being treated as decisions. | draft |
| REQ-1.3-003 | m16t must recognize decisions declared in **Markdown lists**. | Some decisions are concise choices—such as format, naming, or default-behavior picks—that do not need a separate section or table. A list lets authors record a compact summary of related choices cleanly. | draft |
| REQ-1.3-004 | m16t must distinguish list items that declare decisions from ordinary Markdown list items. | Authors frequently use lists for rejected options, trade-offs, or consequences alongside declared decisions (see :rr:REQ-1.3-003). Authors need to include those ordinary list items without them being treated as decisions. | draft |
| REQ-1.3-005 | m16t must recognize decisions declared in **Markdown tables**. | A table lets authors group several decisions in one place alongside supporting columns—such as the outcome, rationale, trade-offs, or status—so readers can scan multiple decisions together. | draft |
| REQ-1.3-006 | m16t must distinguish tables that declare decisions from ordinary Markdown tables. | Documents that record decisions often include option-comparison tables or benchmark data alongside decision tables (see :rr:REQ-1.3-005). Authors need to use ordinary tables without them being treated as decision declarations. | draft |
| REQ-1.3-007 | m16t must recognize decisions declared in **Markdown paragraphs**. | In a document written mainly as prose, a single sentence may record a choice right next to the context that explains it. Recognizing decisions in paragraphs lets authors capture that choice in place without restructuring the document. | draft |
| REQ-1.3-008 | m16t must distinguish paragraphs that declare decisions from ordinary Markdown paragraphs. | Most paragraphs in a specification provide background, context, or discussion of options rather than finalized choices (see :rr:REQ-1.3-007). Authors need ordinary prose to stay prose without m16t treating it as a decision declaration. | draft |
| REQ-1.3-009 | m16t must recognize the outcome of a declared decision and treat a declaration without an outcome as invalid. | Without a clear outcome, authors and reviewers cannot tell what was actually decided. | draft |
| REQ-1.3-010 | m16t must recognize rationale separately from the outcome when provided and must not reject a declaration solely because rationale is omitted. | When rationale is provided, reviewers need to tell what was decided apart from why the choice was made. However, not every decision needs a separate rationale—for example, when the surrounding context already explains the choice, when the team does not require it, or when an author records the choice first and documents trade-offs later. | draft |
| REQ-1.3-011 | m16t must recognize a decision’s status when provided and leave it unset when omitted, without rejecting the declaration on that basis. | Some teams track individual decision states (such as proposed, approved, or superseded), while others rely on the containing document’s status or assign a status later. Making per-decision status optional—and leaving it unset when omitted—gives teams flexibility without misrepresenting an author’s intent. | draft |
| REQ-1.3-012 | m16t must preserve a decision’s identity across revisions to its content. | Teams revisit decisions to clarify wording, document newly discovered consequences, or refine rationale without intending to record a new decision. Preserving its identity keeps existing references and review discussions tied to the same choice as it evolves, and keeps separate decisions distinct even when their wording matches. | draft |
| REQ-1.3-013 | m16t must report when multiple decisions declared in the same document share the same identity. | Authors and reviewers need every decision in a document to be unambiguously identifiable. Allowing duplicate decision identities makes decision logs, review discussions, and citations ambiguous. | draft |

### :rcs:1.4 - Decision references

This section describes how m16t recognizes references to decisions in the same document or another file, distinguishes them from ordinary mentions, verifies that referenced decisions exist, and resolves them unambiguously.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.4-001 | m16t must recognize references to decisions declared locally in the same document. | Requirements, prose, or later choices in a document often build on a decision recorded in the same file. Recognizing local decision references lets authors point back to that choice instead of repeating its outcome and rationale, while allowing m16t to track those connections as the document evolves. | draft |
| REQ-1.4-002 | m16t must recognize references to decisions declared externally in another document. | Specifications frequently follow choices recorded in separate documents, such as an ADR. Recognizing external decision references lets authors cite the governing decision without copying its rationale, while allowing m16t to trace how decisions shape other documents. | draft |
| REQ-1.4-003 | m16t must distinguish decision references from ordinary mentions of a decision and from literal examples (such as code blocks or inline code). | Authors need to discuss a decision by name or code—or show reference examples—without turning ordinary prose or literal examples into citations or triggering missing-target reports. | draft |
| REQ-1.4-004 | m16t must verify that a referenced decision exists and report when the target is missing. | Authors and reviewers need to know when a citation points to a decision that was never declared, mistyped, removed, or points to a different item type, so broken references can be fixed instead of going unnoticed. | draft |
| REQ-1.4-005 | m16t must resolve a decision reference only when a single matching decision declaration exists, and leave it unresolved while reporting ambiguity when multiple match. | Authors and reviewers need every citation to lead to one clear choice. Guessing among competing declarations would silently hide an error instead of letting authors fix the ambiguity. | draft |

## Acceptance Criteria

- `REQ-1.0-001`: Given a document containing a requirement, a decision, and a rule, m16t preserves each item's distinct semantic type rather than collapsing them into one generic item type.
- `REQ-1.0-002`: Given a declared requirement, m16t classifies it as a requirement rather than a decision or a rule.
- `REQ-1.0-003`: Given a declared decision, m16t classifies it as a decision rather than a requirement or a rule.
- `REQ-1.0-004`: Given a declared rule, m16t classifies it as a rule rather than a requirement or a decision.
- `REQ-1.1-001`: Given a requirement declared in a Markdown heading, m16t recognizes it as a requirement.
- `REQ-1.1-002`: Given a document with a heading that declares a requirement and an ordinary heading with the same visible title, m16t treats only the declaring heading as a requirement.
- `REQ-1.1-003`: Given requirements declared in separate Markdown list items, m16t recognizes each requirement.
- `REQ-1.1-004`: Given a list containing a declared requirement and a note, m16t recognizes only the declaration as a requirement.
- `REQ-1.1-005`: Given two requirements declared in a Markdown table, m16t recognizes both.
- `REQ-1.1-006`: Given a table that declares requirements and a separate table of example data, m16t recognizes requirements only from the declaring table.
- `REQ-1.1-007`: Given a requirement declared in a Markdown paragraph, m16t recognizes it as a requirement.
- `REQ-1.1-008`: Given a paragraph that declares a requirement and another paragraph that explains it, m16t recognizes only the declaring paragraph as a requirement.
- `REQ-1.1-009`: In each supported declaration form, m16t identifies the statement even if neither optional field is provided. A declaration without a statement is not valid.
- `REQ-1.1-010`: In each supported declaration form, m16t identifies provided reasoning separately from the statement, even when status is omitted. Omitting reasoning alone does not invalidate the declaration.
- `REQ-1.1-011`: In each supported declaration form, m16t identifies an authored status even when reasoning is omitted. An omitted status does not invalidate the declaration and remains unset rather than defaulting to draft.
- `REQ-1.1-012`: When an author revises an existing requirement and adds a separate requirement, m16t recognizes the revision as the same catalog entry and the addition as a new one.
- `REQ-1.1-013`: Given two requirement declarations in the same document that share the same identity, m16t reports a duplicate identity.
- `REQ-1.2-001`: Given a reference to a requirement declared locally in the same document, m16t recognizes it as a requirement reference and identifies the target requirement.
- `REQ-1.2-002`: Given a reference to a requirement declared externally in another document, m16t recognizes it as a requirement reference and identifies both the target document and the target requirement.
- `REQ-1.2-003`: Given a requirement reference, ordinary prose that mentions a non-existent requirement by name or code, and a reference written inside inline code or a code block, m16t recognizes only the actual reference as a citation and does not report the mention or literal example as a missing target.
- `REQ-1.2-004`: Given a requirement reference with no matching requirement declaration (including when only a decision matches the target), m16t leaves it unresolved and reports that the target is missing.
- `REQ-1.2-005`: Given a requirement reference with one matching requirement declaration, m16t resolves it to that declaration. Given multiple matching requirement declarations, m16t leaves it unresolved and reports ambiguity rather than picking one.
- `REQ-1.3-001`: Given a decision declared in a Markdown heading, m16t recognizes it as a decision.
- `REQ-1.3-002`: Given a document with a heading that declares a decision and an ordinary heading with the same visible title, m16t treats only the declaring heading as a decision.
- `REQ-1.3-003`: Given decisions declared in separate Markdown list items, m16t recognizes each decision.
- `REQ-1.3-004`: Given a list containing a declared decision and a rejected option note, m16t recognizes only the declaration as a decision.
- `REQ-1.3-005`: Given two decisions declared in a Markdown table, m16t recognizes both.
- `REQ-1.3-006`: Given a table that declares decisions and a separate table comparing options, m16t recognizes decisions only from the declaring table.
- `REQ-1.3-007`: Given a decision declared in a Markdown paragraph, m16t recognizes it as a decision.
- `REQ-1.3-008`: Given a paragraph that declares a decision and another paragraph that provides background, m16t recognizes only the declaring paragraph as a decision.
- `REQ-1.3-009`: In each supported declaration form, m16t identifies the outcome even if neither optional field is provided. A declaration without an outcome is not valid.
- `REQ-1.3-010`: In each supported declaration form, m16t identifies provided rationale separately from the outcome, even when status is omitted. Omitting rationale alone does not invalidate the declaration.
- `REQ-1.3-011`: In each supported declaration form, m16t identifies an authored status even when rationale is omitted. An omitted status does not invalidate the declaration and remains unset rather than defaulting to a status value.
- `REQ-1.3-012`: When an author revises an existing decision and adds a separate decision (even with matching wording), m16t recognizes the revision as the same decision and the addition as a separate one.
- `REQ-1.3-013`: Given two decision declarations in the same document that share the same identity, m16t reports a duplicate identity.
- `REQ-1.4-001`: Given a reference to a decision declared locally in the same document, m16t recognizes it as a decision reference and identifies the target decision.
- `REQ-1.4-002`: Given a reference to a decision declared externally in another document, m16t recognizes it as a decision reference and identifies both the target document and the target decision.
- `REQ-1.4-003`: Given a decision reference, ordinary prose that mentions a non-existent decision by name or code, and a reference written inside inline code or a code block, m16t recognizes only the actual reference as a citation and does not report the mention or literal example as a missing target.
- `REQ-1.4-004`: Given a decision reference with no matching decision declaration (including when only a requirement matches the target), m16t leaves it unresolved and reports that the target is missing.
- `REQ-1.4-005`: Given a decision reference with one matching decision declaration, m16t resolves it to that declaration. Given multiple matching decision declarations, m16t leaves it unresolved and reports ambiguity rather than picking one.

## Risks & Assumptions

- A requirement's statement describes what is required, reasoning explains why it exists, and status describes where it stands. Similarly, a decision's outcome describes what was decided, rationale explains why, and status describes where it stands. In both cases, status belongs to the item, not the containing document.
- Recognizing a reference establishes what kind of item the author intended to cite. Resolution is a separate step that can fail.

## Open Questions

None.
