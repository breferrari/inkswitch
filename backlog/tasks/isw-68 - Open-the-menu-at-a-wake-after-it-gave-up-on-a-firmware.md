---
id: ISW-68
title: Open the menu at a wake after it gave up on a firmware
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T03:16:40Z'
updated_date: '2026-12-29T03:19:37Z'
field_updated_at:
  status: '2026-12-29T03:19:37.903Z'
  assignee: '2026-12-29T03:19:37.903Z'
  content: '2026-12-29T03:19:37.903Z'
labels:
  - finding
  - US2
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
ordinal: 59000
workflow_history:
  - at: '2026-12-29T03:16:45Z'
    status: To Do
  - at: '2026-12-29T03:19:37Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
After three crashes the menu opens (FR-006). If nobody chooses, it sleeps after five minutes. Power then wakes the reader, and the loader begins a new count, so the firmware that keeps crashing starts three times more before the menu opens again. Found in the review of ISW-49. A firmware that starts there also meets the pin that holds the touch chip's power off.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, a wake after that sleep opens the menu, and the firmware does not start in between
- [x] #2 A choice in the menu still starts either firmware, with a new count
- [x] #3 A wake of a firmware begins a new count, as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Keep the count at a wake if it had reached its limit: only the menu can have slept then, because a firmware's start begins a new count. Test it in common/, and count the starts in the case of keys.py that has this sleep.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Criterion 1: 'the panel hangs after three crashes, from the start' in keys.py counts one first start of the firmware now. It failed before, with two. Criteria 2 and 3: common/test/test_crash.c, and the other cases of keys.py. The loader has 19,520 bytes of 32,768.
<!-- SECTION:NOTES:END -->
