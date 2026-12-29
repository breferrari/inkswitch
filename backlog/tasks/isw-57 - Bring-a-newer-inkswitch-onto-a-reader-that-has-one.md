---
id: ISW-57
title: Bring a newer inkswitch onto a reader that has one
status: To Do
assignee: []
created_date: '2026-12-28T23:30:16Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 50000
workflow_history:
  - at: '2026-12-28T23:30:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Today a newer loader or menu app gets onto a reader only by restore and install. That puts nvs and littlefs back to the day of the backup. An owner needs one command that writes the new menu app and loader and leaves the firmwares, their settings and the record as they are. If the table changed too, it says so and names the way. The contract of the command is a change of the spec, so the maintainer approves it first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the command and its contract
- [ ] #2 In the emulator, each cut leaves a reader that starts, or that the same command brings back
- [ ] #3 Both slots, nvs, littlefs, otadata and the record are the same before and after
- [ ] #4 On a reader, the menu is the new one and both firmwares start
<!-- AC:END -->
