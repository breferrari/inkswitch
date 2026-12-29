---
id: ISW-59
title: Open the boot menu with one move
status: To Do
assignee: []
created_date: '2026-12-28T23:30:27Z'
updated_date: '2026-12-28T23:35:19Z'
field_updated_at:
  content: '2026-12-28T23:35:19.867Z'
labels: []
milestone: 001-boot-menu
dependencies:
  - ISW-9
ordinal: 52000
workflow_history:
  - at: '2026-12-28T23:30:31Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the X4 Pro, Reset turns the reader off and leaves the old picture, and Power then opens the menu. That feels like a step too many. Try on a reader: hold Power, press Reset, keep holding until the menu shows. If it works, say so in the README, the menu's words and the profile. If not, say what the hardware allows. SC-002 counts one reset and two presses. What is true on this reader may need a change of the spec, which is the maintainer's.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 It is written down what holding Power through a Reset does
- [ ] #2 The texts say the shortest way that works
- [ ] #3 The maintainer decided about the count in SC-002
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Some firmwares have a mode of their own for a held Power, such as CrossPoint with Power and Right at a wake. Watch what the chosen firmware does when Power is still held.
<!-- SECTION:NOTES:END -->
