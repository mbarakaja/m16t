---
id: TODO-BRD-001
type: brd
title: Multi-device freemium todo platform
version: 1.0.0
owner: product-ops
updated_at: 2026-01-10
status: approved
---

# Multi-device freemium todo platform

Users expect their personal and work checklists to stay in sync across desktop
browsers and phones, with a clear free tier and a paid Pro upgrade path.

## Requirements

| :rt:Code | Requirement | Reasoning | Priority | Acceptance criteria | Status |
| --- | --- | --- | --- | --- | --- |
| BUS-001 | Each :tr:todo.platform.account can access its todo lists from both web and mobile apps | Cross-device availability is the core retention driver | must | Lists created on web appear on mobile and vice versa | approved |
| BUS-002 | Offer a self-service Free and Pro :tr:todo.platform.plan model | Free tier drives adoption while Pro monetizes power users | must | Free accounts are capped at 3 lists; Pro accounts have unlimited lists | approved |
| BUS-003 | Mobile users can manage tasks without an active internet connection | Commuters and travelers abandon apps that fail offline | must | Offline edits sync automatically when connectivity returns | approved |
