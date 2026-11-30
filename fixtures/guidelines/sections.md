---
id: guide-sections-sample
type: guide-eng
title: Guideline sections fixture
version: 0.1.0
owner: test-team
updated_at: 2026-10-30
status: draft
---

# Guideline sections

## :rcs:1 - Test documentation

Applies to all automated tests.

### :rcs:1.1 - Descriptions

Use concise behavioral descriptions.

#### :rc:R001 Describe intent

A test must explain the behavior it verifies.

```markdown
## :rcs:99 - Example only
### :rc:R999 Not a live rule
```

### :rcs:1.2 - Structure

#### :rc:R004 Keep test phases clear

Arrange, act, and assert must be distinguishable.

## :rcs:2 - Network testing

Only applies when the subject makes external HTTP calls.

### :rc:R005 Exercise the real client

Intercept external requests at the network boundary.

## :rcs:11 - References

This section owns context, not additional rules.

## Uncoded appendix

:rc:R006 Preserve legacy unsectioned rules during migration.
