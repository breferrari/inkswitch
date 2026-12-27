---
id: ISW-19
title: Make the installer back up and verify
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:23Z'
updated_date: '2026-12-27T23:59:02Z'
field_updated_at:
  content: '2026-12-27T22:58:20.795Z'
  status: '2026-12-27T23:59:02.099Z'
  assignee: '2026-12-27T23:59:02.099Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-18
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
ordinal: 19000
workflow_history:
  - at: '2026-12-27T22:54:25Z'
    status: To Do
  - at: '2026-12-27T23:59:02Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'inkswitch backup' and 'check --backup', as the contract has them. The core compares the file's hash with the chip's MD5 and writes the description. The adapter reads (FR-008).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A backup whose file was changed afterwards fails its check
- [ ] #2 On a reader, a backup equals the file of proof P1
<!-- AC:END -->
