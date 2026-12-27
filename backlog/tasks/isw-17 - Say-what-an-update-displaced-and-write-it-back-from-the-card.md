---
id: ISW-17
title: Say what an update displaced and write it back from the card
status: To Do
assignee: []
created_date: '2026-12-27T22:54:18Z'
updated_date: '2026-12-27T22:55:03Z'
field_updated_at:
  content: '2026-12-27T22:55:03.344Z'
labels:
  - phase-3
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-16
  - ISW-15
  - ISW-10
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 17000
workflow_history:
  - at: '2026-12-27T22:54:20Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: when the layout changed, name the displaced firmware and offer to write it from its copy in /inkswitch/ on the card into the slot the updated firmware left. Without a copy, name the installer command (FR-014, decision-2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, after a simulated update the menu names the displaced firmware and restores it from the card
- [ ] #2 Without a copy it names the command and writes nothing
- [ ] #3 On a reader, after a real update of the hosted firmware both start again, written down
<!-- AC:END -->
