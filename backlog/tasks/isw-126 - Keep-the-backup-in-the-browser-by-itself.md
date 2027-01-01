---
id: ISW-126
title: Keep the backup in the browser by itself
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:56:22Z'
updated_date: '2027-01-01T13:55:49Z'
field_updated_at:
  status: '2027-01-01T13:55:49.829Z'
  assignee: '2026-12-31T19:00:16.118Z'
  content: '2027-01-01T13:55:49.829Z'
labels:
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-122
references:
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/mock/README.md
documentation:
  - doc-2
ordinal: 110000
workflow_history:
  - at: '2026-12-31T11:56:26Z'
    status: To Do
  - at: '2026-12-31T19:00:16Z'
    from: To Do
    status: In Progress
  - at: '2026-12-31T20:55:46Z'
    checked: {ac: [1, 2, 3, 5, 6, 7, 8, 9]}
  - at: '2027-01-01T13:55:49Z'
    from: In Progress
    status: Done
    checked: {ac: [4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/files and web/page. The backup is the first part of the work, after the yes. The page keeps it in the storage of the browser, reads it back and compares it with the reader's own checksum, and gives a copy as one download. No folder is asked for, and no file is asked back. FR-007 has the rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 After the yes a backup is made, kept and checked without another click, and a write begins only then (principle III)
- [x] #2 If the browser has no room or refuses, nothing is written and the page says what to do
- [x] #3 Tried in Chromium and in Firefox
- [x] #4 The form of the download is settled, and FR-030 says it
- [x] #5 A proof of its own replaces the folder window of p9-browser-backup.md
- [x] #6 The page says that the backup holds passwords
- [x] #7 Restore a backup lists the kept ones by date and by what they hold, with a way to delete each, and takes a file too
- [x] #8 The file name on the last screen gives the file again
- [x] #9 A restore takes a kept backup without a file. The button Put it back as it was is in ISW-127
- [x] #10 A deletion can be taken back while its row is on the screen, and an owner without a reader can delete too
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. web/files/kept.js, new: keeps backups in the browser's own storage for files, a folder for each. It writes the flash, closes it, reads it back and compares, and writes the description last. A folder without a description is no backup, and is removed at the next look at the list. A lock of the browser, which all windows of the page share, is held while one is written, so a second window waits and removes nothing. A Chromium is asked not to clear the storage, because it decides that without a question. Firefox would ask the owner, so it is not asked. The page has an address of its own, so no other page shares the storage. It lists, gives and deletes.
2. web/page/save.js and backup.js: after the click the page reads, compares with the chip's checksum, keeps, reads again, and hands out one download. It goes on without waiting for that: the page cannot see whether it arrived. If the browser holds it back, the name on the last screen gives it again. What each browser does with a download that comes minutes after the click goes into the proof. No folder, no file given back, no further click. Without room, or if the browser refuses, there is no backup and nothing is written. The page says so, and what to do. A private window loses the kept one when it is closed, and a page cannot tell that it is in one. There the download is what stays.
3. The restore, as in the mock: the kept ones by date and by what they hold, each with Restore and Delete, the line about the passwords, and a place for a file. It takes the new form, and still the two files of an earlier backup or of the command line. That the backup is from this very reader is compared by the rules before the first write, as now.
4. A flash file alone (FR-030): given at the same place, its description is made again if the reader has exactly that on it. Else it is refused. It no longer has a fold of its own on the backup's screen, because that screen goes.
5. The form of the download waits for the maintainer: one archive with both files is proposed. Only one file of the code knows the form.
6. web/files/folder.js goes, with its tests and the folder window in the proof p9. What p9 showed of the read moves to the new proof. The new proof says what was seen in Chromium and in Firefox.
7. The list and the typed yes stay as they are until ISW-127, which is next and puts all of it behind one click. ISW-122, the faster read, is a pull request of its own. The checkbox that skips the backup is ISW-121. That a kept backup counts only while the flash equals it, outside of begun work (FR-007), is not needed here: this task makes a new one each time. ISW-127 and ISW-98 take that up.
8. Tests first: a kept backup equals the flash; a storage that is full, that refuses, that gives back other bytes; a page closed in the middle; two backups in one minute; a second window in the middle of a backup; a delete; a restore from a kept one without a file; the old two files; the flash alone, with the same and with another reader. In Chromium and Firefox, then on the emulated chip.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The mock shows the list, Delete and the link now.

Evidence: docs/proofs/p12-browser-kept-backup.md, and web/test/kept.test.mjs, backup.test.mjs, restore.test.mjs and archive.test.mjs. The maintainer said yes on 2026-12-31 to the archive, the group for backups of another reader, the screen for a backup that could not be kept, and the sentence that the browser keeps a copy. Open is 4: the maintainer's yes to the words of FR-030.

The maintainer said yes on 2026-12-31 to the words of FR-030, to Owner in the contract, to Undo, and to the list under About this version.
<!-- SECTION:NOTES:END -->
