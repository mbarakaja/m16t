---
id: guide-api-001
type: guide-eng
title: API testing guidelines
version: 1.0.0
owner: platform-team
updated_at: 2026-01-12
status: published
---

# API testing guidelines

## :rcs:1 - Integration tests

Applies to all HTTP and sync endpoints.

### :rcs:1.1 - Behavior and intent

#### :rc:R001 Exercise real persistence

Integration tests must run against a real database instance rather than mocking
the storage layer.

#### :rc:R002 Describe test intent

Each test name must state the observable behavior it verifies.
