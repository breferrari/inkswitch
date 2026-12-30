---
id: ISW-87
title: Let the shared rules lead install, add, update and restore
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:12Z'
updated_date: '2026-12-30T00:21:26Z'
field_updated_at:
  status: '2026-12-30T00:21:26.984Z'
  assignee: '2026-12-29T23:41:24.511Z'
  content: '2026-12-30T00:21:26.984Z'
labels:
  - phase-2
milestone: 002-web-installer
dependencies:
  - ISW-86
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 73000
workflow_history:
  - at: '2026-12-29T22:09:14Z'
    status: To Do
  - at: '2026-12-29T23:41:24Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T23:45:25Z'
    checked: {ac: [1, 2, 4, 5, 6, 7, 8]}
  - at: '2026-12-30T00:21:26Z'
    from: In Progress
    status: Done
    checked: {ac: [3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core/src/lead.rs asks for one compare, read or write at a time. installer/cli/src/write/ answers with esptool. Nothing else is in this pull request. Follows decision-21 and contracts/rules-for-the-page.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The recorded calls to esptool are the same as before
- [x] #2 After a failed answer the lead stops, says what state the reader is in, and says what to do (FR-010)
- [x] #3 The scripts install.py, add.py, update.py and chip.py pass
- [x] #4 The lead builds for wasm32-unknown-unknown and touches no port
- [x] #5 The proofs say that the next write on a reader is the first one after the move (principle VI)
- [x] #6 installer/cli/tests/calls/ has no change in this pull request, and the other tests of the commands have none
- [x] #7 After each cut that the emulator's scripts make, the state that the lead names is what the emulated reader then does
- [x] #8 A stop shows no address of a reader
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
chip.py holds restore too, with cuts.

remove and restore --other-reader go through the same loop and move with it. Both are in the record. The lead asks two things that contracts/rules-for-the-page.md does not name: the address of the reader, and whether what comes before the first write is ready. The contract is that of the page, so its rows are changed with ISW-91, after the maintainer's yes.

What #7 holds: the scripts check that the lead names "may not start" for the loader and the table and for nothing else, and then start every other cut. So "starts" is seen. "May not start" is the rule that the commands had before, and no script starts those cuts. A loader that was damaged before the list is in the tests of the lead alone.

New with the lead: a read that gives fewer bytes than were asked for ends the look. Before, the rules found a difference then. And after the yes, any difference from what the first look found ends it, also one after which the list would begin with the same write.

On b305160, the last commit with code: chip.py with the real esptool 138 of 138. install.py 106, add.py 78, update.py 32 and remove.py 132 starts, all as expected.
<!-- SECTION:NOTES:END -->
