---
name: prd-authoring
description: >-
  Guide for writing and reviewing clear, human-readable Product Requirements Documents (PRDs)
  with testable product behavior, user-centered reasoning, and clean acceptance criteria.
---

# Writing PRDs

Use this skill when drafting, reviewing, or refining a Product Requirements Document (PRD).

## What belongs in a PRD

A PRD defines **observable product behavior**—what the product must do from the outside and why it matters to the people using it.

- **Keep it behavioral, not technical.** Focus on what a user or reviewer can observe. Leave exact syntax, file formats, parsing mechanics, internal components, and low-level lint rules for a TRD.
- **Stay grounded in reality.** When working on an existing project, check the codebase before claiming how something works today. Don't invent behavior—but if something is genuinely important to the product even though the code doesn't support it yet, include it deliberately and be transparent about the gap.
- **Start with the "why" of your core concepts.** If the product separates concepts (for example, *requirements*, *decisions*, and *rules*), explain what each one means semantically and why keeping them separate matters before diving into details.

## Requirements vs. Reasoning

Every requirement table pairs two distinct perspectives:

- **Requirement (product behavior, testable):** State an externally observable obligation on the product (for example, `m16t must ...`). Keep it focused on one behavior so it can be reviewed, accepted, referenced, and tested on its own.
- **Reasoning (user perspective, not tested):** Explain *why* the requirement exists from the author's or reviewer's point of view—what they are trying to do, what flexibility they need, or what goes wrong without it. Never just rephrase the requirement.

**Example:**
- **Requirement:** `m16t must distinguish headings that declare requirements from ordinary Markdown headings.`
- **Reasoning:** `A document can contain both ordinary headings and headings that declare requirements. Authors need to use both without ordinary headings being treated as requirements.`

### Quick checks for each row
- **Can someone test the Requirement?** Once syntax is chosen in a TRD, a tester should be able to tell clearly what passes and what fails without guessing.
- **Does the Reasoning explain the human value?** If a requirement is about a tool feature (like recognizing references), explain why the *tool* needs to do it—not something users could already do in plain text.
- **Does each row own its own meaning?** Put a concept's definition and justification on its own row rather than repeating the same list of definitions across multiple rows.
- **Split distinct behaviors and failure modes.** If writing the Acceptance Criterion forces you to test several different outcomes in one check (such as both missing targets and ambiguous matches), split the requirement into smaller rows. Each row should be easy to review, test, and cite on its own.

## Writing style

Write in plain, natural English—like you are explaining the behavior clearly to a teammate.

- **Avoid robotic phrasing.** Prefer natural wording (*"requirements declared locally in the same document"*) over clunky hyphenated modifiers (*"same-document requirement reference"*).
- **Remove grammatical ambiguity.** If a phrase like *"in the same document"* could refer to two different things, add a few words to make the meaning unmistakable.
- **Don't repeat rules across rows.** If one requirement already covers what happens when a target is missing, you don't need to keep adding *"even if the target is missing"* to every recognition requirement.
- **Keep vocabulary consistent.** Pick one term for a concept (for example, *declared* rather than switching between *defined* and *declared*) and use it throughout the document.

## Keeping the document consistent

A good PRD stays aligned from top to bottom as it evolves:

- **Core sections:** Problem, Users, In Scope, Out of Scope, Requirements (grouped into logical sections), Acceptance Criteria, Risks & Assumptions, and Open Questions.
- **1:1 Acceptance Criteria:** Give every requirement its own pass/fail Acceptance Criterion. Include negative cases where they matter (ordinary Markdown, literal examples in code blocks, omitted optional fields, wrong-kind targets).
- **Keep scope in sync:** Whenever you add, move, or remove a requirement, update **In Scope**, **Out of Scope**, **Acceptance Criteria**, and **Open Questions** so nothing contradicts anything else.
- **Avoid split or duplicate rules:** Keep related behaviors together instead of scattering one behavior across multiple sections.
- **Respect review status:** Add new or unreviewed requirements as `draft`. Move them to `in-review` or `accepted` only when the author is ready.

## How to work with the author

- **Be genuinely critical.** Don't just agree with what is on the page. Call out vague wording, untestable requirements, missing edge cases, duplicates, and scope conflicts directly.
- **Go one step at a time.** When reviewing or refining a section, work through one requirement or one decision at a time instead of dumping a wall of feedback at once.
