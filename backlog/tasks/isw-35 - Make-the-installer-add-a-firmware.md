---
id: ISW-35
title: Make the installer add a firmware
status: To Do
assignee: []
created_date: '2026-12-28T10:52:15Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-20
ordinal: 33000
workflow_history:
  - at: '2026-12-28T10:52:17Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'add', as the contract has it. It writes a released image into the slot that is not chosen, with a name for it, and a copy to the card's folder when the card is reachable (FR-013). Split from ISW-20, which installs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test shows no esptool write command is issued without a checked backup and a yes
- [ ] #2 On a reader, after add both firmwares are in the boot menu, and the one that was there starts with its books and settings
- [ ] #3 In the emulator, each cut between two steps of add leaves a firmware that starts
<!-- AC:END -->
