---
id: ISW-120
title: Tell the owner why a firmware refuses its own update
status: To Do
assignee: []
created_date: '2026-12-30T16:06:28Z'
labels: []
dependencies:
  - ISW-112
references:
  - specs/001-boot-menu/spec.md
ordinal: 104000
workflow_history:
  - at: '2026-12-30T16:06:31Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
With two firmwares both slots are marked as read-only (ISW-112). A firmware that is asked to update itself says only that the update or the write failed: CrossPoint 2.1.0 'Update failed', CrossInk 2.1.0 'ERASE_FAIL', Licorice 'Install failed. The current system was not changed'. An owner may take that for a fault. The boot menu is where they can read what it is, and that inkswitch add or the page brings the new version. Where in the menu it stands, and its words, are for the maintainer.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An owner with two firmwares can read in the boot menu how a firmware is updated
- [ ] #2 A reader whose slots are not marked does not show it
- [ ] #3 The menu stays readable on each panel, seen in pictures of the emulator
<!-- AC:END -->
