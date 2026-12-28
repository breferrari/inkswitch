---
id: ISW-32
title: Leave the crash register alone when a firmware uses it
status: Done
assignee: []
created_date: '2026-12-28T10:22:54Z'
updated_date: '2026-12-28T10:29:25Z'
field_updated_at:
  status: '2026-12-28T10:29:25.114Z'
  assignee: '2026-12-28T10:29:25.114Z'
  content: '2026-12-28T10:29:20.449Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 30000
workflow_history:
  - at: '2026-12-28T10:22:56Z'
    status: To Do
  - at: '2026-12-28T10:26:26Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T10:29:20Z'
    checked: {ac: [1, 2, 3]}
  - at: '2026-12-28T10:29:25Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The loader writes RTC_CNTL_STORE0 at each start, so a firmware that keeps a value there loses it. The loader could write it only while it holds 0 or the loader's own mark. The cost: a stray value from anything else turns the count off until a power-on clears it. From the review of ISW-15.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The loader leaves a value that is neither 0 nor its own as it is, and counts nothing then
- [x] #2 A test on a computer covers it
- [x] #3 The plan and the README say what holds then
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Tests first, in common/test/test_crash.c: a word that is neither 0 nor ours is left as it is and counts nothing, also after three crashes. 0 and our own word are written as now.
2. common/isw_crash: a function that says whether the word may be written, and the loader writes only then.
3. An emulator case: the test app keeps a value in RTC_CNTL_STORE0 over a restart and a sleep, finds it again, and crashes do not open the menu.
4. plan.md, the README's section for the makers of a firmware, and the proof note say what holds then: a stray value turns the count off until a power-on, a value that begins with our mark by chance is taken for ours, and a 0 that a firmware wrote cannot be told from an unused register, which loses nothing.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Built. 31 checks on a computer, 24 cases with keys and 12 of starts in the emulator. On a reader, read the register once right after a power-on: that it is 0 is the word of ESP-IDF's header.
<!-- SECTION:NOTES:END -->
