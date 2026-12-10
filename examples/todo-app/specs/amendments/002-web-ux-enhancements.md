---
id: TODO-AMD-002
type: amendment
title: Web task list UX enhancements
version: 1.0.0
owner: web-product
updated_at: 2026-02-05
status: draft
depends_on:
  - WEB-PRD-001
  - PLAT-PRD-001
---

# Web task list UX enhancements

## Free-tier quota messaging

Free accounts may own up to 3 active task lists before seeing an upgrade
prompt. :rc:REQ-001

## Safety confirmations

- :rc:REQ-002 Show a confirmation dialog before deleting a task list.
- :rc:REQ-003 Allow undoing a task completion for 5 seconds.

## Keyboard and error handling

| Code        | Behavior                                                           |
| ----------- | ------------------------------------------------------------------ |
| :rc:REQ-004 | Support keyboard shortcuts for creating and completing tasks       |
| :rc:REQ-005 | Roll back optimistic updates if the sync API rejects them          |
