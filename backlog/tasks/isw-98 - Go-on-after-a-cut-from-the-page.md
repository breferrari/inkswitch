---
id: ISW-98
title: Go on after a cut from the page
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:10:01Z'
updated_date: '2027-01-01T15:01:00Z'
field_updated_at:
  status: '2026-12-31T11:05:13.063Z'
  assignee: '2026-12-31T11:05:13.063Z'
  content: '2027-01-01T15:01:00.455Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-97
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 84000
workflow_history:
  - at: '2026-12-29T22:10:04Z'
    status: To Do
  - at: '2026-12-31T11:05:13Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The object Work in installer/web and web/page/. What was begun is read from the reader and the backup, never from the page's memory.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 After a cut at each write, a page opened anew finishes the work or puts the backup back (FR-012, SC-002)
- [ ] #2 The page says what the reader does until then
- [ ] #3 The names come from the record on the reader if it is there
- [ ] #4 A failed write stops the work and says what to do next (FR-010)
- [ ] #5 The screen after a cut offers Continue before Put it back as it was, with the words of the mock
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Core: a look that ends in Neither keeps what it read, so the caller can hold it against another list. No new question, and no change to the calls to esptool.
2. installer/web/src/again.rs: the owner gives the two files of the backup and the files of the new firmwares, all at once and in any order. The rules read the reader once, over the ranges that a list may write, and plan from the backup alone, as the first run did. Each way to put the files into the slots is one plan. The one of which a cut leaves this very reader is the set-up that was begun. Nothing is taken from the page's memory.
   - None fits: nothing is written, and the page leads to the restore. It says what can be the reason: other files, a choice in the boot menu or an update since the cut, or a loader or menu app of another version of this page where the reader has one.
   - Two fit only where the cut was in the first firmware: the one of which the slot has the beginning is taken. Where that doesn't tell them apart, as after an erase, the page asks.
   - The reader is as in the backup: nothing was begun from this one. If a slot in it is empty or not whole, the page says that it may be a backup from after the cut.
   - Everything is there already: the page says so.
3. The names: from the record on the reader where this set-up wrote it, for each firmware that it names. They cannot be changed then. Any other name is asked for, filled in with the suggestion.
4. It goes on at every write, those in the loader and the table too, because the plan needs only the backup. What the reader is refused for beyond its table still counts. The command line stays as it is.
5. The list says what was there before the set-up, what will be there, which steps are done, what the reader does until then (from the rules, and as 'may not start' in the loader and the table), and asks for a typed yes.
6. The lead looks once more after the yes, as always. A second run that stops before its first write says that this run wrote nothing, and not that the reader is untouched. The page restarts the reader only when all is done.
7. The page: 'Go on with a set-up' beside 'Restore a backup' where a reader is damaged or has a part of inkswitch, and with the question about a cut on the first screen. The end of a cut set-up names both ways and the files for them. Only in the build with --untried.
8. Tests: each start and choice, cut at the first and the last piece of each write, gone on with files in the other order, against the flash of a run without a cut; a second cut in the same write and in a later one; a cut inside the record, gone on with other names; a cut right after the erase; the backup from after the cut; a choice in the menu since; other files; another reader; a loader of another build. The page in Chromium and Firefox. On the emulated chip in both: cuts in a firmware, otadata, the menu app, the record, the loader and the table, and the page opened anew.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The command line's install refuses to go on after a cut in the partition table, tells the owner to put the backup back, and the record of its calls holds that. The page has to finish or undo the work there too, which is #1.
<!-- SECTION:NOTES:END -->
