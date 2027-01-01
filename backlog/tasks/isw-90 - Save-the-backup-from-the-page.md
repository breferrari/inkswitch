---
id: ISW-90
title: Save the backup from the page
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:36Z'
updated_date: '2026-12-31T20:55:47Z'
field_updated_at:
  status: '2026-12-30T10:11:41.994Z'
  assignee: '2026-12-30T02:39:35.853Z'
  content: '2026-12-31T20:55:47.480Z'
labels:
  - phase-3
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-89
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 76000
workflow_history:
  - at: '2026-12-29T22:09:39Z'
    status: To Do
  - at: '2026-12-30T02:39:35Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T03:20:55Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7]}
  - at: '2026-12-30T03:32:57Z'
    unchecked: {ac: [4]}
  - at: '2026-12-30T10:11:41Z'
    from: In Progress
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ and the object Backup in installer/web. The flash and its description stay together: see Backup in specs/002-web-installer/data-model.md and "Backup" in plan.md.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The page compares the bytes with the chip's checksum in memory, and makes no file before they are equal (FR-007, principle III)
- [x] #2 With showDirectoryPicker both files go into the picked folder, are read again and compared. An older file is never written over
- [x] #3 Without it both are downloads that the owner gives back once
- [ ] #4 A close that did not come back, a full disk, and a folder that the browser refuses were tried in a browser, and each says what to do
- [x] #5 A lost description is made again only if the flash file equals the connected reader (FR-030)
- [x] #6 The page says that the files are private and that a restore needs both (FR-023), and has no way to send them (FR-022)
- [x] #7 `inkswitch check --backup` takes the page's backup, and the page takes that of the command line
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Backup in installer/web: the reader's address, the size, the description after the chip's own sum. 2. web/files: a folder that the owner picks, or two downloads. 3. The step on the page: where to, the read, the comparison, the files, and every end. 4. The emulated chip and the command line take each other's backup. 5. Try the real windows of Chromium and Firefox.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What the page read of the firmwares before (ISW-89) is no part of a backup: the reader may have run since. A backup is one read of the whole flash, held against the chip's own sum, or else each kept piece is compared with that sum first, and all of them are dropped when the connection ends.

Until question 1 is answered, everything is built but the object that reads the address. Nothing that reads it is merged before.

A backup opens the way to a write only if it equals the reader at that moment. An older one of the same reader can be restored and opens nothing else.

Say at the save: choose a folder that no service copies, because the file holds the passwords of the owner's networks. No address and no serial number in a file's name. While the page waits, the reader is awake on its battery. Not now restarts it, also with an update on trial. The checksum of the chip takes a while after the bar is full. A file that came out wrong is no backup, may hold everything, and is the owner's to delete.

The bytes leave the page's memory when the step ends, and go into no storage of the browser. A test holds that no request leaves the page from the first byte on.

Keep a description made by the page in the test data of the command line, with an address that is plainly made up. The folder windows of macOS and Windows are for ISW-92.

Evidence: 1, 3, 5 and 6 in web/test/backup.test.mjs and boundaries.test.mjs. 2 there and in docs/proofs/p9-browser-backup.md. 4: the full disk and the refused folder in Chromium, by hand. The close that did not come back was made up in the page's tests in a browser, because no disk was found that does it. 7: installer/cli/tests/page.rs, and tests/browser/emulated_page_test.mjs with the emulated chip. Question 1 is still open, and the merge waits for it.

Criterion 4 is open again: two of its three were tried, and the close that does not come back is made up in the tests. The maintainer says whether that counts.

Question 1 is answered, and the rows are in the contract. A firmware that was made for another model is now a refusal of the rules in Found: Check compares the slots with Lists, and gives no backup after that (installer/cli/tests/page.rs, web/test/connect.test.mjs).

To try for criterion 4: serve the page, save the backup onto a USB stick, and pull the stick while the page writes the file. The page has to say that this is no backup, and what to do. The other two of the criterion were tried in Chromium.

The folder window of criteria 2 and 4 is gone with ISW-126, where the browser keeps the backup. What is left of 4, a disk that is really full, is in docs/proofs/p12-browser-kept-backup.md under what was not shown.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T02:50:07Z

> May the contract specs/002-web-installer/contracts/rules-for-the-page.md get these rows? (1) Backup: for a new one it asks the chip for the two words of the reader's address, and puts them into the description. Nothing else reads them, and the page never shows them. (2) Work: it compares that address before the first write, and says ready. (3) Work: how often the page tries a piece again, and that the chip's own sum of the whole range was right before it answers done. (4) Work: a write names a source and a range in it, and carries no bytes. (5) Lists: the releases that the page got, and which file a slot holds if it was made for another model. (6) That finding is one of the page, or a refusal in Found. Recommended: yes to 1 to 5, and a refusal in Found for 6.

Answered 2026-12-30T10:11:40Z

> Yes to 1 to 5, and a refusal in Found for 6. Given by the maintainer on 2026-12-30.
<!-- SECTION:QUESTIONS:END -->
