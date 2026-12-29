---
id: ISW-73
title: Give the emulator's scripts limits by the emulated clock
status: To Do
assignee: []
created_date: '2026-12-29T12:40:57Z'
updated_date: '2026-12-29T12:41:10Z'
field_updated_at:
  labels: '2026-12-29T12:41:10.377Z'
labels: []
dependencies: []
ordinal: 63000
workflow_history:
  - at: '2026-12-29T12:40:59Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A limit by the computer's clock measures the computer. On 2026-12-29 put_back.py ran into it twice while other programs ran, and the right lines came right after. The same happened on PR 52. The second run passed each time. The presses go by the emulated clock already.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 No case of put_back.py, back.py or chip.py fails because the computer is busy: its limit goes by the reader's clock, and one by the computer's is there only against a program that hangs
- [ ] #2 A case that is wrong still fails, shown by one that is made wrong
<!-- AC:END -->
