---
id: ISW-29
title: Take the record out of the loader
status: To Do
assignee: []
created_date: '2026-12-28T10:14:39Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 28000
workflow_history:
  - at: '2026-12-28T10:14:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: the loader reads the record at each start and only prints what it found. Since ISW-15 nothing it decides needs the record. Without it, a start and a wake are shorter and the loader is smaller (FR-002, principle VII).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The loader reads no record, and says no line about it
- [ ] #2 The emulator's cases pass, with the menu app's line as the one that is checked
- [ ] #3 Code in common/ that nothing uses then is gone
<!-- AC:END -->
