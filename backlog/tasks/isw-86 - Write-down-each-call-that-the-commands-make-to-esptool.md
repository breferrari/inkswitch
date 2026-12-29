---
id: ISW-86
title: Write down each call that the commands make to esptool
status: To Do
assignee: []
created_date: '2026-12-29T22:09:09Z'
updated_date: '2026-12-29T22:11:04Z'
field_updated_at:
  content: '2026-12-29T22:11:04.256Z'
labels:
  - phase-2
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 72000
workflow_history:
  - at: '2026-12-29T22:09:11Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A test in installer/cli that records each call of esptool, with its arguments and order, for install, add, update and restore, also for a second run after a cut. It is there before the commands move onto the shared steps, and stays the same after. Follows decision-21.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The record holds install, add, update and restore, each whole and gone on with after a cut
- [ ] #2 A changed argument, order or number of calls fails the test
- [ ] #3 Nothing in the commands changes in this pull request
<!-- AC:END -->
