---
id: ISW-86
title: Write down each call that the commands make to esptool
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:09Z'
updated_date: '2026-12-29T23:26:38Z'
field_updated_at:
  status: '2026-12-29T23:20:10.851Z'
  assignee: '2026-12-29T23:17:23.956Z'
  content: '2026-12-29T23:26:38.380Z'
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
  - at: '2026-12-29T23:17:23Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T23:20:10Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A test in installer/cli that records each call of esptool, with its arguments and order, for install, add, update and restore, also for a second run after a cut. It is there before the commands move onto the shared steps, and stays the same after. Follows decision-21.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The record holds install, add, update and restore, each whole and gone on with after a cut
- [x] #2 A changed argument, order or number of calls fails the test
- [x] #3 Nothing in the commands changes in this pull request
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
One test that runs each command on the stand-in whole, and again after a cut in the middle of each write. The record is text files beside it: arguments, order, how it ended, and the length and hash of the bytes that a write or a comparison got.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
#1: installer/cli/tests/calls/ has install with two firmwares and with one in the second slot, add into either slot, update and restore. Each is there whole and as the run after a cut in each of its writes. The cut run itself is held to be the beginning of the whole one. A cut before or after a write is not in the record: the tests of each command hold those. #2: a changed argument, two calls the other way round, a missing call and another hash each failed the test. #3: only tests are in it. ISW-87 moves the commands and must leave these files as they are.

Also in the record: a run after a first write that did not compare, install with one firmware in the first slot, and remove and restore --other-reader with all features. Three of the runs end in a refusal: install again after a cut in the partition table. The owner is told the command that puts the backup back, which a_cut_at_each_write in installer/cli/tests/install.rs holds.
<!-- SECTION:NOTES:END -->
