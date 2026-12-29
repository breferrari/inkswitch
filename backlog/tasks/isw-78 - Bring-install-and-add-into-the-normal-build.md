---
id: ISW-78
title: Bring install and add into the normal build
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T15:26:46Z'
updated_date: '2026-12-29T15:43:18Z'
field_updated_at:
  status: '2026-12-29T15:34:12.022Z'
  assignee: '2026-12-29T15:27:10.130Z'
  content: '2026-12-29T15:43:18.106Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 66000
workflow_history:
  - at: '2026-12-29T15:26:48Z'
    status: To Do
  - at: '2026-12-29T15:27:10Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T15:34:12Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both worked on the maintainer's reader on 2026-12-29, with two released firmwares, and so did the way back, restore. Until now only a build with a switch had them, so nobody could set up two firmwares with the normal one. The maintainer said yes on 2026-12-29. remove and restore --other-reader were never on a reader and stay out.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The normal build offers install and add, and its help shows them
- [x] #2 remove and restore --other-reader are refused before a file or a reader is looked at
- [x] #3 What the commands, the contract and the documents say of a try on a reader is true
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Rename the build's feature from install to untried: it holds remove and restore --other-reader. 2. Take install and add out of it, in the program, its help and its tests. 3. The test of what the normal build offers has the two that stay out. 4. Correct what the texts, the contract, CONTRIBUTING, AGENTS and the README say. 5. Nothing about what a command does changes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Criteria 1 and 2: the test only_what_was_tried_on_a_reader_is_offered, and the release build, which has the question of install in it and no text of remove. The feature is called untried now, by what is left in it. What install and add say before the yes, 'This was tested on a reader, and on an emulated one', was true already: docs/proofs/two-firmwares-on-a-reader.md.

add on the reader ran before PR 66, so its look at the revisions of the chip and of the fuse block ran on emulated chips alone. It is the first thing to look at when add runs on a reader next: if it goes wrong, it refuses and writes nothing.
<!-- SECTION:NOTES:END -->
