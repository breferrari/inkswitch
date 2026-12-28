---
id: ISW-32
title: Leave the crash register alone when a firmware uses it
status: To Do
assignee: []
created_date: '2026-12-28T10:22:54Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 30000
workflow_history:
  - at: '2026-12-28T10:22:56Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The loader writes RTC_CNTL_STORE0 at each start, so a firmware that keeps a value there loses it. The loader could write it only while it holds 0 or the loader's own mark. The cost: a stray value from anything else turns the count off until a power-on clears it. From the review of ISW-15.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The loader leaves a value that is neither 0 nor its own as it is, and counts nothing then
- [ ] #2 A test on a computer covers it
- [ ] #3 The plan and the README say what holds then
<!-- AC:END -->
