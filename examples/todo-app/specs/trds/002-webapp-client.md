---
id: WEB-TRD-001
type: trd
title: Web app client architecture
version: 1.0.0
owner: web-team
updated_at: 2026-01-19
status: in-review
depends_on:
  - WEB-PRD-001
  - PLAT-TRD-001
---

# Web app client architecture

Implements the browser SPA for :rr:WEB-PRD-001/REQ-2.1-001,
:rr:WEB-PRD-001/REQ-2.1-002, and :rr:WEB-PRD-001/REQ-2.2-001 on top of
:rr:PLAT-TRD-001/TECH-001 and :rr:PLAT-TRD-001/TECH-003.

## Requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| TECH-001 | Apply optimistic UI updates for :tr:todo.tasks.item edits with rollback on server rejection | Keeps keyboard interactions instant even on high-latency connections | must | Toggle latency is under 16 ms locally and rolls back with a toast on 4xx/5xx | in-review |
| TECH-002 | Intercept HTTP 402 `plan_limit_exceeded` responses from :rr:PLAT-TRD-001/TECH-002 to open the upgrade modal | Connects backend quota enforcement directly to :rr:WEB-PRD-001/REQ-2.2-001 | must | Hitting the 4th list opens the Pro upgrade dialog without losing the typed list name | draft |
