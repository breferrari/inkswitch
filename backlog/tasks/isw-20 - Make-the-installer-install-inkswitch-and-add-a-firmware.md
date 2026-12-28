---
id: ISW-20
title: Make the installer install inkswitch and add a firmware
status: To Do
assignee: []
created_date: '2026-12-27T22:54:26Z'
updated_date: '2026-12-28T00:06:18Z'
field_updated_at:
  content: '2026-12-28T00:06:18.400Z'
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of ISW-18: the battery cannot be read over USB, and a write at 0x0 that is cut off can leave a reader that does not start. The question before a write has to say "charged and on the cable".

From the review of ISW-18 and ISW-19: check knows our loader by the text "inkswitch loader: ", which another loader could carry. Before install or remove decides from that, use the description that ESP-IDF puts into a bootloader. A write gets a function of its own that never tries again. A backup counts only if check --backup passes it, and its MAC address is that of the reader.
<!-- SECTION:NOTES:END -->
