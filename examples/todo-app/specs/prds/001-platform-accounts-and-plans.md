---
id: PLAT-PRD-001
type: prd
title: Platform accounts, data, and subscription plans
version: 1.0.0
owner: platform-product
updated_at: 2026-01-15T09:00:00Z
status: approved
depends_on:
  - TODO-BRD-001
related_to: []
supersedes: []
---

# Platform accounts, data, and subscription plans

This specification defines the backend account lifecycle, multi-list ownership,
and Free/Pro plan entitlements supporting :rr:TODO-BRD-001/BUS-001 and
:rr:TODO-BRD-001/BUS-002.

## Concepts

### :td:todo.tasks.list Task list

A Task list is a named collection of :tr:todo.tasks.item entries owned by a
single :tr:todo.platform.account.

## Requirements

### :rcs:1.1 - Accounts and authentication

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-1.1-001 | Users can sign up and sign in to an :tr:todo.platform.account with email and password | Required to associate lists with a persistent identity across devices | must | Verified accounts receive session tokens usable on web and mobile | approved |
| REQ-1.1-002 | Users can export and delete their :tr:todo.platform.account and all owned lists | Required for user trust and privacy compliance | must | Deletion purges all owned lists and items within 24 hours | approved |

### :rcs:1.2 - Plans and quotas

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| REQ-1.2-001 | Free :tr:todo.platform.plan accounts may own up to 3 active :tr:todo.tasks.list collections | Encourages upgrade to Pro while keeping the free tier genuinely useful | must | Creating a 4th list on Free returns a plan-limit error with upgrade details | approved |
| REQ-1.2-002 | Pro :tr:todo.platform.plan accounts may own unlimited lists and full sync history | Primary value proposition for paid subscribers | must | Upgrading to Pro lifts list limits immediately without re-login | approved |
