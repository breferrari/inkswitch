---
id: ISW-24
title: >-
  Replace the installer decision with a Rust core under the command line and the
  browser
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:57:41Z'
updated_date: '2026-12-27T22:57:46Z'
field_updated_at:
  status: '2026-12-27T22:57:46.379Z'
  assignee: '2026-12-27T22:57:46.379Z'
  content: '2026-12-27T22:57:46.379Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 24000
workflow_history:
  - at: '2026-12-27T22:57:43Z'
    status: To Do
  - at: '2026-12-27T22:57:46Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The maintainer decided on 2026-12-27 that the installer's logic is one Rust core, used by a command line now and a web page next, over adapters that only move bytes. Purpose: bring the decision, the plan and the installer's tasks in line. Checked against: decision list, plan.md, ISW-18 to ISW-21 and ISW-23.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A decision records the Rust core and supersedes decision-3
- [ ] #2 plan.md and the tasks ISW-4, ISW-18 to ISW-21 and ISW-23 say the same
<!-- AC:END -->
