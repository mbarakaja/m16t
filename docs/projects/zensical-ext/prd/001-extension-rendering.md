---
id: ZENSICAL-EXT-PRD-001
type: prd
title: Zensical extension rendering
version: 0.1.0
owner: zensical-ext-product
updated_at: 2026-12-15
status: draft
---

# Zensical extension rendering

## Problem

Standard Markdown and Zensical out of the box do not understand `m16t` markers or specification frontmatter. When `m16t` documents are published directly with Zensical, raw authoring markers appear verbatim in the rendered pages—confusing readers instead of presenting clear, readable labels, document metadata, and navigable links to referenced requirements, decisions, rules, and terms. Without a Zensical extension, teams cannot publish their authored `m16t` specifications as a human-readable documentation site without either exposing raw syntax or maintaining separate, hand-edited copies.

## Users

Readers and authors of spec documents.

## Requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-001 | Render the ID, version, and status from frontmatter at the top of a supported spec document. | Readers can immediately identify a document's ID, version, and status without inspecting raw frontmatter. | must | Supported spec documents display their frontmatter ID, version, and status above the page content; ordinary Markdown pages and unsupported document types do not. | draft |
| REQ-002 | Hide recognized :tr:m16t.markup.marker tokens in rendered output. | Readers should not see raw authoring syntax mixed into the document. | must | Recognized markers do not appear in rendered pages; literal examples (such as inside code blocks or inline code) remain visible. | draft |
| REQ-003 | Render the identifier of a declared :tr:m16t.markup.semantic-element distinctly from ordinary prose. | Readers can immediately recognize traceable identifiers rather than mistaking them for regular text. | must | Declared identifiers (such as requirement, decision, rule, and section codes) are visually distinguished from surrounding prose. | draft |
| REQ-004 | Give each declared :tr:m16t.markup.semantic-element a stable linkable target. | Readers and other documents can link directly to any declared element without links breaking when surrounding wording changes. | must | Each declared semantic element has a unique, stable link target within the site that stays the same when surrounding text or titles are edited. | draft |
| REQ-005 | Visually indicate the semantic type of a declared table in its header. | Readers can tell what kind of items a table lists (such as requirements or decisions) at a glance without seeing raw markers. | must | Requirement and decision tables display a clear type indicator in the table header; ordinary tables and literal examples are unchanged. | draft |
| REQ-006 | Render resolved references to a declared :tr:m16t.markup.semantic-element as clickable links to its target. | Readers can navigate directly from a citation to the referenced element on the same page or another page. | must | Valid same-page and cross-page references render as links to their declared target; unresolved, ambiguous, or literal example references are not turned into links. | draft |
| REQ-007 | Display the human-readable term name rather than the global ID when rendering term declarations and term references. | Readers see natural domain vocabulary in prose and headings instead of machine identifiers. | must | Term declarations show the term title without the global ID, and resolved term references display the canonical term name as linked text. | draft |
| REQ-008 | Render a generated terminology table of declared terms and their definitions where requested by an author. | Readers can browse all shared terms in one place while authors maintain each definition once at its source. | must | A terminology directive expands in place into a sorted table of valid terms and their definitions, with each term linking to its declaration; if no valid terms exist, an empty-state message is shown instead. | draft |
| REQ-009 | Support strict and non-strict build modes for `m16t` validation errors. | Authors can preview drafts with warnings while teams can fail builds when specs contain broken or invalid `m16t` content. | must | In strict mode, `m16t` errors fail the site build; in non-strict mode, errors are reported and the build continues without turning unresolved or ambiguous references into links. | draft |
