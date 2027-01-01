---
id: ISW-98
title: Go on after a cut from the page
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:10:01Z'
updated_date: '2027-01-01T19:01:30Z'
field_updated_at:
  status: '2027-01-01T18:16:49.979Z'
  assignee: '2026-12-31T11:05:13.063Z'
  content: '2027-01-01T19:01:30.932Z'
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
  - at: '2027-01-01T18:16:49Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The object Work in installer/web and web/page/. The browser that began keeps the list of writes, and how far it came is read from the reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After a cut at each write, a page opened anew finishes the work or puts the backup back (FR-012, SC-002)
- [x] #2 The page says what the reader does until then
- [x] #3 A failed write stops the work and says what to do next (FR-010)
- [x] #4 The screen after a cut offers Continue before Put it back as it was, with the words of the mock
- [x] #5 Nothing is planned again: Continue finishes the kept list, with its names, and only on the reader that it was made for
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Core: the list of a set-up as bytes (installer/core/src/kept.rs): each write, what it compares, what was there before, the reader's address, a number of the format and a SHA-256. No settings of a firmware. The same module reads it again, and gives nothing for a damaged list or another format. Work on such a list looks where the cut was, as for the command line, and begins there. A reader that fits nowhere gets no write.
2. installer/web: Plan gives the list, and Check makes a Plan from it again for the reader that it was made for.
3. Page: the browser keeps the list beside the backup before the first write, and forgets it when the set-up is done, when the backup is back, when nothing was written, or when its backup was deleted. If it cannot keep it, the work goes on, and only the open page can go on after a cut.
4. A reader with a kept list leads to the cut screen: Continue, and Put it back as it was. In another browser there is only the restore.
5. Tests: each write cut and gone on with against a run without a cut, a second cut, another reader, one that was used since, a damaged list, and no settings in it. On the emulated chip in a page opened anew: the loader first, then the table, a firmware and the record.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The command line's install refuses to go on after a cut in the partition table, tells the owner to put the backup back, and the record of its calls holds that. The page has to finish or undo the work there too, which is #1.

Evidence. Each write of a list cut, gone on with, and compared with a run without a cut: installer/cli/tests/page_again.rs, with a second cut, a reader that was used since, another reader and a damaged list. In the page: six cuts finished by the same page and by one opened anew, two readers with a list each, no room for the list, and a write that arrives wrong three times (web/test/setup.test.mjs). On the emulated chip: cut in the loader, the table, a firmware and the record. A page opened anew went on, and left the same 16 MB as the command line without a cut. From the same four cuts a page in another browser brought the backup back.
Approved by the maintainer on 2027-01-01: another computer only puts the backup back, a kept list may be written to its own reader, 'Check the cable and continue, on this computer.', and the line about a firmware's own update also in its box.

Before the page speaks of a cut, the rules look how far the list came. Nothing of it, or all of it, is no cut: the page was closed between keeping the list and the first write, the backup came back another way, or the page was closed after the last write. Then the list goes and the page shows what is on the reader. A list also goes with its backup, at once.
<!-- SECTION:NOTES:END -->
