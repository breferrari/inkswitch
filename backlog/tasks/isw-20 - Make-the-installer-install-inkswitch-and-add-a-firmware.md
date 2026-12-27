---
id: ISW-20
title: Make the installer install inkswitch and add a firmware
status: To Do
assignee: []
created_date: '2026-12-27T22:54:26Z'
updated_date: '2026-12-27T22:58:21Z'
field_updated_at:
  content: '2026-12-27T22:58:21.390Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-19
  - ISW-16
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
ordinal: 20000
workflow_history:
  - at: '2026-12-27T22:54:28Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'install' and 'add'. The core makes the list of writes and refuses to make one without a checked backup and a yes. The adapter writes what the list says and nothing else. 'add' writes the copy to the card's folder when the card is reachable (FR-007 to FR-009, FR-013).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test shows no esptool write command is issued without a checked backup and a yes
- [ ] #2 On a reader, after install the firmware it had starts with its books and settings, and after add both are in the boot menu
<!-- AC:END -->
