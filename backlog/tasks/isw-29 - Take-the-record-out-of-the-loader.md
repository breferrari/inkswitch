---
id: ISW-29
title: Take the record out of the loader
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T10:14:39Z'
updated_date: '2026-12-28T10:29:51Z'
field_updated_at:
  status: '2026-12-28T10:29:51.871Z'
  assignee: '2026-12-28T10:29:51.871Z'
  content: '2026-12-28T10:29:51.871Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 28000
workflow_history:
  - at: '2026-12-28T10:14:41Z'
    status: To Do
  - at: '2026-12-28T10:29:51Z'
    from: To Do
    status: In Progress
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

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Change what run.py expects first: no line of the loader about the record. It fails.
2. Remove say_what_the_record_holds() and find_record() from the loader, then the C reader of the partition table, which nothing uses after that. The installer has its own reader in Rust, with the same test data.
3. Bring the plan, the README, the test data's README and the notes on ISW-14 along.
<!-- SECTION:PLAN:END -->
