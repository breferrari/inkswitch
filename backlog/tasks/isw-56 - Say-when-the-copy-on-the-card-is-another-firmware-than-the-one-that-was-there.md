---
id: ISW-56
title: Say when the copy on the card is another firmware than the one that was there
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:10Z'
updated_date: '2026-12-29T14:58:20Z'
field_updated_at:
  content: '2026-12-28T23:35:22.541Z'
  status: '2026-12-29T14:58:20.679Z'
  assignee: '2026-12-29T14:58:20.679Z'
labels: []
milestone: 001-boot-menu
dependencies:
  - ISW-17
ordinal: 49000
workflow_history:
  - at: '2026-12-28T23:30:15Z'
    status: To Do
  - at: '2026-12-29T14:58:20Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ISW-17 writes a displaced firmware back from a file on the card. Everything that can write to the card can change that file, an app in a firmware included. The record has room for a SHA-256 for each slot. Compare the file with the one that was displaced, and say on the screen whether it is the same. Another file is not refused: an owner may put a newer version there. An image without a SHA-256 of its own cannot be compared, and the menu says that too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, the menu tells the same file, another version and a file that cannot be compared apart, before it writes
- [ ] #2 Nothing is written before the owner confirms
- [ ] #3 If the record keeps the SHA-256 of the displaced firmware, its format, the test data in C and Rust and an older record without it are covered
<!-- AC:END -->
