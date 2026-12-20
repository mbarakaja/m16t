---
id: MARKUP-PRD-004
type: prd
title: Documents
version: 0.1.0
owner: markup-product
updated_at: 2026-12-12
status: draft
---

# Documents

## Problem

Authors need to know which kinds of Markdown documents m16t supports and when a document's type affects body validation. Naming a type should not imply that an authoring template is a mandatory part of the markup language.

## Users

- Authors choosing between a product, business, or technical specification, an architectural decision, an amendment, a guideline, or an ordinary Markdown page.
- Reviewers and downstream product authors determining which body rules apply to a document.

## In Scope

The supported document types, their purposes, and the body structures Core recognizes or constrains by type. The [documents reference](../../../reference/documents/index.md) describes typical uses. Refer to the [Frontmatters PRD](003-frontmatter.md) for field validation and the [Requirements PRD](001-requirements.md) for requirement-recognition behavior.

## Out of Scope

Authoring templates and their editorial sections, frontmatter field formats, marker grammar, workspace discovery settings, CLI and LSP behavior, and rendering.

## Requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-001 | Core must distinguish ordinary Markdown from the seven explicit traceability document types. | Authors can choose a document by purpose, without inferring its type from a path or document ID. | should | Recognize `prd` for product needs, `brd` for business requirements, `trd` for technical requirements, `adr` for architecture decisions, `amendment` for targeted specification changes, `guide-eng` for engineering rules, and `guide-design` for design rules.; Type is explicit and independent of the authored ID or location. Accept supported mixed-case type values and reject an unsupported value rather than treating it as another supported type.; A page with no top-level `type` remains ordinary Markdown. | draft |
| REQ-002 | Core must recognize the non-guideline specification structures in PRDs, BRDs, TRDs, ADRs, and amendments without requiring an authoring template. | Authors can choose the body structure appropriate to the document while preserving consistent validation wherever a structure is used. | should | Given valid metadata and ordinary body prose, do not reject any of these types merely because a template section or declaration is absent.; Recognize authored requirements in headings and table rows as described by :rr:MARKUP-PRD-001/REQ-1.1-001 and :rr:MARKUP-PRD-001/REQ-1.1-005.; In an ADR, a decisions table can appear without a Requirements heading. | draft |
| REQ-003 | Engineering and design guidelines must use explicit guideline rules and may organize them into sections without specification-style table ownership. | Reusable engineering and design obligations need stable rule identities even when authors reorganize guidance. | should | A minimal `guide-eng` or `guide-design` can contain unsectioned rules or context-only sections. Neither requires a requirements table.; An ordinary table with no explicit rule declarations does not declare guideline rules.; Only the two guideline types may declare `device` applicability; the allowed values and global default are defined in the Frontmatters PRD. | draft |

## Acceptance Criteria

For each supported type, validate one minimal typed fixture and one representative body using the supported structures. Include an ordinary page, an unsupported type, and contrasting specification and guideline fixtures. Check that editorial template headings are not required.

## Risks & Assumptions

- Examples in the reference illustrate a type's typical layout; they do not prove that its editorial sections are required.

## Open Questions

Should a future product change make any editorial sections mandatory for particular document types? This PRD specifies no new template enforcement.
