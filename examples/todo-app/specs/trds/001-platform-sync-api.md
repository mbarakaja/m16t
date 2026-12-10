---
id: PLAT-TRD-001
type: trd
title: Platform accounts and sync API
version: 1.0.0
owner: platform-team
updated_at: 2026-01-18
status: in-review
depends_on:
  - PLAT-PRD-001
---

# Platform accounts and sync API

Implements account authentication (:rr:PLAT-PRD-001/REQ-1.1-001), plan quota
enforcement (:rr:PLAT-PRD-001/REQ-1.2-001, :rr:PLAT-PRD-001/REQ-1.2-002), and
multi-device list sync. All integration tests follow :rr:guide-api-001/R001 and
:rr:guide-api-001/R002.

## Requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| TECH-001 | Issue short-lived JWT access tokens and rotating refresh tokens per :tr:todo.platform.account | Supports both browser cookies and mobile keychain sessions securely | must | Expired access tokens refresh cleanly without logging the user out | approved |
| TECH-002 | Enforce :tr:todo.platform.plan list quotas transactionally in the create-list endpoint | Prevents race conditions from allowing Free accounts to exceed 3 lists | must | Concurrent create requests past limit 3 return HTTP 402 `plan_limit_exceeded` | in-review |
| TECH-003 | Expose idempotent delta-sync endpoints stamped with a monotonic server cursor | Allows web and mobile clients to retry mutations safely and resume after offline gaps | must | Replaying a client mutation ID returns HTTP 200 without duplicating a :tr:todo.tasks.item | in-review |
