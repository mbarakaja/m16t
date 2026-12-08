---
id: TODO-ADR-001
type: adr
title: Local-first offline storage
version: 1.0.0
owner: platform-team
updated_at: 2026-01-16
status: approved
depends_on:
  - MOB-PRD-001
---

# Local-first offline storage

To satisfy :rr:MOB-PRD-001/REQ-3.1-001 and :rr:MOB-PRD-001/REQ-3.1-002, mobile
clients store pending mutations locally before syncing them to the platform API.

## Use SQLite for local mutation queues :dc:D1

Each mobile client persists pending :tr:todo.tasks.item changes in an embedded
SQLite database so uncommitted edits survive app restarts and OS kills.

## Additional decisions

| :dt:Code | Decision | Rationale | Status |
| --- | --- | --- | --- |
| D2 | Resolve completion conflicts with last-write-wins timestamps | Simple, predictable behavior for single-boolean task completion | approved |
