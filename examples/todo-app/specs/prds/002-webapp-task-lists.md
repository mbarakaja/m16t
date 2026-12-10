---
id: WEB-PRD-001
type: prd
title: Web app multi-list management
version: 1.0.0
owner: web-product
updated_at: 2026-01-17
status: approved
depends_on:
  - PLAT-PRD-001
---

# Web app multi-list management

Defines the browser experience for creating, organizing, and completing tasks
across multiple lists, backed by :rr:PLAT-PRD-001/REQ-1.1-001 and
:rr:PLAT-PRD-001/REQ-1.2-001.

## Requirements

### :rcs:2.1 - List navigation and editing

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-2.1-001 | Signed-in users can switch between multiple :tr:todo.tasks.list views in a sidebar | Desktop users manage separate work, personal, and project lists simultaneously | must | Selecting a list loads its items in under 200 ms | approved |
| REQ-2.1-002 | Users can create, edit, reorder, and complete a :tr:todo.tasks.item using keyboard shortcuts | Fast keyboard entry differentiates the web app for daily power users | should | Enter creates a task, Space toggles completion, and arrows move focus | approved |

### :rcs:2.2 - Plan upgrade flow

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-2.2-001 | Display an in-app Pro upgrade prompt when a Free user hits the 3-list limit | Turns the quota boundary from :rr:PLAT-PRD-001/REQ-1.2-001 into a clear conversion moment | must | Prompt explains Pro benefits and links directly to checkout | draft |
