---
id: MARKUP-PRD-001
type: prd
title: Requirements
version: 0.1.0
owner: markup-product
updated_at: 2026-12-15
status: draft
---

# Requirements

## Problem

Authors need to express requirements in the Markdown layout that fits their work and cite requirements without repeating them. Reviewers need to tell what is required, why it matters, and whether a citation points to the intended requirement.

## Users

- Specification authors who write requirements and cite them in their documents.
- Reviewers who compare requirement statements, evaluate reasoning, and check that references point to the right requirements.

## In Scope

Recognizing requirements declared in Markdown headings, tables, list items, and paragraphs, identifying their required statement and any reasoning or status provided, preserving their identity across revisions, and reporting duplicate identities; recognizing requirement references to the same document or another file, verifying that their targets exist, and resolving each reference only when a single matching declaration of the right kind exists.

## Out of Scope

Core semantic definitions of traceable item types, sections, and scopes (see the [Semantics PRD](000-semantics.md)), decisions (see the [Decisions PRD](002-decisions.md)), exact marker syntax and field encoding, other requirement declaration forms, document-type and frontmatter rules, implementation, CLI and LSP interfaces, and rendering.

## Terms

### :td:m16t.markup.requirement Requirement

An obligation that must be satisfied—something the product, system, or process must do or uphold.

## Requirements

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

## Acceptance Criteria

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

## Risks & Assumptions

- A requirement's statement describes what is required, reasoning explains why it exists, and status describes where it stands. Status belongs to the item, not the containing document.
- Recognizing a reference establishes what kind of item the author intended to cite. Resolution is a separate step that can fail.

## Open Questions

None.
