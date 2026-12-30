---
id: ISW-94
title: Add the command setup
status: To Do
assignee: []
created_date: '2026-12-29T22:09:49Z'
updated_date: '2026-12-30T01:49:20Z'
field_updated_at:
  content: '2026-12-30T01:49:20.795Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-93
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 80000
workflow_history:
  - at: '2026-12-29T22:09:51Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/cli, by specs/002-web-installer/contracts/setup-command.md. Behind `untried` until it was tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One backup and one typed yes for both slots (FR-002)
- [ ] #2 A second run with the same backup goes on after a cut
- [ ] #3 Before the yes it says what goes and is then only in the backup
- [ ] #4 chip.py runs it against the emulated chip
- [ ] #5 The documents name the command where it is offered
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-93: show the slot that gets a copy of the firmware that runs, with that word, before the yes. Leave the difference about an undone update as it is until the maintainer decided.
<!-- SECTION:NOTES:END -->
