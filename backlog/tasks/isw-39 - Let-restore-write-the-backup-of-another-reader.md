---
id: ISW-39
title: Let restore write the backup of another reader
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T12:21:19Z'
updated_date: '2026-12-29T16:56:04Z'
field_updated_at:
  status: '2026-12-29T16:56:04.053Z'
  assignee: '2026-12-29T02:08:35.860Z'
  content: '2026-12-29T16:56:04.053Z'
labels:
  - phase-4
  - US5
milestone: 001-boot-menu
dependencies:
  - ISW-38
ordinal: 35000
workflow_history:
  - at: '2026-12-28T12:21:21Z'
    status: To Do
  - at: '2026-12-29T02:08:35Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T11:28:16Z'
    checked: {ac: [1]}
  - at: '2026-12-29T11:28:18Z'
    checked: {ac: [2]}
  - at: '2026-12-29T11:28:19Z'
    checked: {ac: [3]}
  - at: '2026-12-29T16:56:04Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The contract has 'restore --other-reader'. ISW-38 builds restore for the same reader only, because the review found that this option does more than it seems: it destroys the state of a reader that may have no backup of its own (principle III), and it may copy an identity, such as a sign-in or a device key, and not only networks. The core has to refuse unless both readers fit the same profile and flash size. The option lifts the check of the address and nothing else.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The question says that the backup is from another reader, and what that copies
- [x] #2 Another model, chip or flash size is refused, with the option too
- [x] #3 The reader that is written to is protected as the maintainer decides
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Core: whether the backup of one reader may go to another: address, model, revisions of the firmwares; tests first. 2. Command line: --other-reader, a backup of the connected reader made and compared first, its note, going on after a cut, the words. 3. Contract and the page on ways back. 4. chip.py with the real esptool, with a cut.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From inkslate's review of ISW-38: install refuses a backup of another reader, so after such a restore the owner needs a new backup before an install. The question should say that too.

The maintainer decided on 2026-12-29 that the command makes the backup itself. A note beside it, .other-reader, tells a cut from a backup of something else: without it an existing file is refused, and once the restore is done or undone the backup is taken only while the reader is as it has it.

Merged with #56. Tried on an emulated reader; two real readers were not tried.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-28T12:21:21Z

> Does restore --other-reader need a checked backup of the reader that is written to? Recommended: yes, as a second option that names it, since nothing else protects what is on that reader. The other way: only a warning in the question.

Answered 2026-12-29T11:27:58Z

> Yes, and the command makes that backup itself, into a new file, as add, update and remove do. The maintainer, 2026-12-29.
<!-- SECTION:QUESTIONS:END -->
