---
id: ISW-39
title: Let restore write the backup of another reader
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T12:21:19Z'
updated_date: '2026-12-29T02:08:35Z'
field_updated_at:
  content: '2026-12-28T12:34:39.083Z'
  status: '2026-12-29T02:08:35.860Z'
  assignee: '2026-12-29T02:08:35.860Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The contract has 'restore --other-reader'. ISW-38 builds restore for the same reader only, because the review found that this option does more than it seems: it destroys the state of a reader that may have no backup of its own (principle III), and it may copy an identity, such as a sign-in or a device key, and not only networks. The core has to refuse unless both readers fit the same profile and flash size. The option lifts the check of the address and nothing else.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The question says that the backup is from another reader, and what that copies
- [ ] #2 Another model, chip or flash size is refused, with the option too
- [ ] #3 The reader that is written to is protected as the maintainer decides
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From inkslate's review of ISW-38: install refuses a backup of another reader, so after such a restore the owner needs a new backup before an install. The question should say that too.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-28T12:21:21Z

> Does restore --other-reader need a checked backup of the reader that is written to? Recommended: yes, as a second option that names it, since nothing else protects what is on that reader. The other way: only a warning in the question.
<!-- SECTION:QUESTIONS:END -->
