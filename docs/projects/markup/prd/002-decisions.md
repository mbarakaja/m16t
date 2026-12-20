---
id: MARKUP-PRD-002
type: prd
title: Decisions
version: 0.1.0
owner: markup-product
updated_at: 2026-12-15
status: draft
---

# Decisions

## Problem

Authors need to record decisions in the Markdown layout that fits their work and cite them without repeating them. Reviewers need to tell what was decided, why it matters, and whether a citation points to the intended decision.

## Users

- Specification and ADR authors who record decisions and cite them in their documents.
- Reviewers who compare decision outcomes, evaluate rationale, and check that references point to the right decisions.

## In Scope

Recognizing decisions declared in Markdown headings, tables, list items, and paragraphs, identifying their required outcome and any rationale or status provided, preserving their identity across revisions, and reporting duplicate identities; recognizing decision references to the same document or another file, verifying that their targets exist, and resolving each reference only when a single matching declaration of the right kind exists.

## Out of Scope

Core semantic definitions of traceable item types, sections, and scopes (see the [Semantics PRD](000-semantics.md)), requirements (see the [Requirements PRD](001-requirements.md)), exact marker syntax and field encoding, document-type and frontmatter rules, implementation, CLI and LSP interfaces, and rendering.

## Terms

### :td:m16t.markup.decision Decision

A settled choice made among alternatives, together with why it was chosen. A decision can shape future work and lead to requirements, but the choice itself is not a :tr:m16t.markup.requirement.

## Requirements

### :rcs:1.1 - Decision declarations

This section describes where authors can declare decisions and what information m16t recognizes in each declaration.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.1-001 | m16t must recognize decisions declared in **Markdown headings**. | A major product or architectural decision often needs context, alternatives considered, trade-offs, and consequences explained underneath it. Giving it its own Markdown section lets authors keep all of that supporting detail together, including lists or comparison tables, with clear boundaries. | draft |
| REQ-1.1-002 | m16t must distinguish headings that declare decisions from ordinary Markdown headings. | A document such as an ADR or PRD contains ordinary headings for context, background, or consequences alongside headings that declare decisions (see :rr:REQ-1.1-001). Authors need to use both without ordinary headings being treated as decisions. | draft |
| REQ-1.1-003 | m16t must recognize decisions declared in **Markdown lists**. | Some decisions are concise choices—such as format, naming, or default-behavior picks—that do not need a separate section or table. A list lets authors record a compact summary of related choices cleanly. | draft |
| REQ-1.1-004 | m16t must distinguish list items that declare decisions from ordinary Markdown list items. | Authors frequently use lists for rejected options, trade-offs, or consequences alongside declared decisions (see :rr:REQ-1.1-003). Authors need to include those ordinary list items without them being treated as decisions. | draft |
| REQ-1.1-005 | m16t must recognize decisions declared in **Markdown tables**. | A table lets authors group several decisions in one place alongside supporting columns—such as the outcome, rationale, trade-offs, or status—so readers can scan multiple decisions together. | draft |
| REQ-1.1-006 | m16t must distinguish tables that declare decisions from ordinary Markdown tables. | Documents that record decisions often include option-comparison tables or benchmark data alongside decision tables (see :rr:REQ-1.1-005). Authors need to use ordinary tables without them being treated as decision declarations. | draft |
| REQ-1.1-007 | m16t must recognize decisions declared in **Markdown paragraphs**. | In a document written mainly as prose, a single sentence may record a choice right next to the context that explains it. Recognizing decisions in paragraphs lets authors capture that choice in place without restructuring the document. | draft |
| REQ-1.1-008 | m16t must distinguish paragraphs that declare decisions from ordinary Markdown paragraphs. | Most paragraphs in a specification provide background, context, or discussion of options rather than finalized choices (see :rr:REQ-1.1-007). Authors need ordinary prose to stay prose without m16t treating it as a decision declaration. | draft |
| REQ-1.1-009 | m16t must recognize the outcome of a declared decision and treat a declaration without an outcome as invalid. | Without a clear outcome, authors and reviewers cannot tell what was actually decided. | draft |
| REQ-1.1-010 | m16t must recognize rationale separately from the outcome when provided and must not reject a declaration solely because rationale is omitted. | When rationale is provided, reviewers need to tell what was decided apart from why the choice was made. However, not every decision needs a separate rationale—for example, when the surrounding context already explains the choice, when the team does not require it, or when an author records the choice first and documents trade-offs later. | draft |
| REQ-1.1-011 | m16t must recognize a decision’s status when provided and leave it unset when omitted, without rejecting the declaration on that basis. | Some teams track individual decision states (such as proposed, approved, or superseded), while others rely on the containing document’s status or assign a status later. Making per-decision status optional—and leaving it unset when omitted—gives teams flexibility without misrepresenting an author’s intent. | draft |
| REQ-1.1-012 | m16t must preserve a decision’s identity across revisions to its content. | Teams revisit decisions to clarify wording, document newly discovered consequences, or refine rationale without intending to record a new decision. Preserving its identity keeps existing references and review discussions tied to the same choice as it evolves, and keeps separate decisions distinct even when their wording matches. | draft |
| REQ-1.1-013 | m16t must report when multiple decisions declared in the same document share the same identity. | Authors and reviewers need every decision in a document to be unambiguously identifiable. Allowing duplicate decision identities makes decision logs, review discussions, and citations ambiguous. | draft |

### :rcs:1.2 - Decision references

This section describes how m16t recognizes references to decisions in the same document or another file, distinguishes them from ordinary mentions, verifies that referenced decisions exist, and resolves them unambiguously.

| :rt:Code | Requirement | Reasoning | Status |
| --- | --- | --- | --- |
| REQ-1.2-001 | m16t must recognize references to decisions declared locally in the same document. | Requirements, prose, or later choices in a document often build on a decision recorded in the same file. Recognizing local decision references lets authors point back to that choice instead of repeating its outcome and rationale, while allowing m16t to track those connections as the document evolves. | draft |
| REQ-1.2-002 | m16t must recognize references to decisions declared externally in another document. | Specifications frequently follow choices recorded in separate documents, such as an ADR. Recognizing external decision references lets authors cite the governing decision without copying its rationale, while allowing m16t to trace how decisions shape other documents. | draft |
| REQ-1.2-003 | m16t must distinguish decision references from ordinary mentions of a decision and from literal examples (such as code blocks or inline code). | Authors need to discuss a decision by name or code—or show reference examples—without turning ordinary prose or literal examples into citations or triggering missing-target reports. | draft |
| REQ-1.2-004 | m16t must verify that a referenced decision exists and report when the target is missing. | Authors and reviewers need to know when a citation points to a decision that was never declared, mistyped, removed, or points to a different item type, so broken references can be fixed instead of going unnoticed. | draft |
| REQ-1.2-005 | m16t must resolve a decision reference only when a single matching decision declaration exists, and leave it unresolved while reporting ambiguity when multiple match. | Authors and reviewers need every citation to lead to one clear choice. Guessing among competing declarations would silently hide an error instead of letting authors fix the ambiguity. | draft |

## Acceptance Criteria

- `REQ-1.1-001`: Given a decision declared in a Markdown heading, m16t recognizes it as a decision.
- `REQ-1.1-002`: Given a document with a heading that declares a decision and an ordinary heading with the same visible title, m16t treats only the declaring heading as a decision.
- `REQ-1.1-003`: Given decisions declared in separate Markdown list items, m16t recognizes each decision.
- `REQ-1.1-004`: Given a list containing a declared decision and a rejected option note, m16t recognizes only the declaration as a decision.
- `REQ-1.1-005`: Given two decisions declared in a Markdown table, m16t recognizes both.
- `REQ-1.1-006`: Given a table that declares decisions and a separate table comparing options, m16t recognizes decisions only from the declaring table.
- `REQ-1.1-007`: Given a decision declared in a Markdown paragraph, m16t recognizes it as a decision.
- `REQ-1.1-008`: Given a paragraph that declares a decision and another paragraph that provides background, m16t recognizes only the declaring paragraph as a decision.
- `REQ-1.1-009`: In each supported declaration form, m16t identifies the outcome even if neither optional field is provided. A declaration without an outcome is not valid.
- `REQ-1.1-010`: In each supported declaration form, m16t identifies provided rationale separately from the outcome, even when status is omitted. Omitting rationale alone does not invalidate the declaration.
- `REQ-1.1-011`: In each supported declaration form, m16t identifies an authored status even when rationale is omitted. An omitted status does not invalidate the declaration and remains unset rather than defaulting to a status value.
- `REQ-1.1-012`: When an author revises an existing decision and adds a separate decision (even with matching wording), m16t recognizes the revision as the same decision and the addition as a separate one.
- `REQ-1.1-013`: Given two decision declarations in the same document that share the same identity, m16t reports a duplicate identity.
- `REQ-1.2-001`: Given a reference to a decision declared locally in the same document, m16t recognizes it as a decision reference and identifies the target decision.
- `REQ-1.2-002`: Given a reference to a decision declared externally in another document, m16t recognizes it as a decision reference and identifies both the target document and the target decision.
- `REQ-1.2-003`: Given a decision reference, ordinary prose that mentions a non-existent decision by name or code, and a reference written inside inline code or a code block, m16t recognizes only the actual reference as a citation and does not report the mention or literal example as a missing target.
- `REQ-1.2-004`: Given a decision reference with no matching decision declaration (including when only a requirement matches the target), m16t leaves it unresolved and reports that the target is missing.
- `REQ-1.2-005`: Given a decision reference with one matching decision declaration, m16t resolves it to that declaration. Given multiple matching decision declarations, m16t leaves it unresolved and reports ambiguity rather than picking one.

## Risks & Assumptions

- A decision's outcome describes what was decided, rationale explains why, and status describes where it stands. Status belongs to the item, not the containing document.
- Recognizing a reference establishes what kind of item the author intended to cite. Resolution is a separate step that can fail.

## Open Questions

None.
