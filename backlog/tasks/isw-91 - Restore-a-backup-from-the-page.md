---
id: ISW-91
title: Restore a backup from the page
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:40Z'
updated_date: '2026-12-30T17:43:40Z'
field_updated_at:
  status: '2026-12-30T17:38:26.032Z'
  assignee: '2026-12-30T16:48:29.078Z'
  content: '2026-12-30T17:43:40.147Z'
labels:
  - phase-4
  - US2
milestone: 002-web-installer
dependencies:
  - ISW-87
  - ISW-90
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 77000
workflow_history:
  - at: '2026-12-29T22:09:42Z'
    status: To Do
  - at: '2026-12-30T16:48:29Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T17:38:26Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The objects Plan and Work in installer/web for restore, web/reader/ for the write, and web/page/. Behind `untried` until it was tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A backup of the page or the command line is restored, and the flash equals it
- [x] #2 A backup of another reader is refused, and so is one that holds a half install
- [x] #3 A loader that is damaged is written again through the download mode
- [x] #4 A cut at each write is finished by the same page opened anew (FR-012)
- [x] #5 The guard opens once, after the typed yes, for the ranges of the list (FR-008)
- [x] #6 The page and the command line write the same bytes (SC-003)
- [x] #7 At the end the page says how to restart by hand (FR-014)
- [x] #8 It passes in Chromium and in Firefox against the emulated chip
- [x] #9 After a cut the page joins a stub that still runs, waits before its first question, and names the way without USB: cable off, press Power, connect again
- [x] #10 What the page tells an owner whose reader it refused, or left in download mode, says how to get it going again
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
What the notes below ask the maintainer about is in contracts/rules-for-the-page.md since they approved it: the address, ready, the tries, the sum of the whole range, the source of a write, and Lists. So nothing there is open.
1. What it does: restore of a backup to the reader that it is from. Not to another reader: that stays with the command line. It is only in a build with untried.
2. installer/web/src/plan.rs: Plan from Check, the large file and its description. It takes range() and beyond_the_table() of the core, so a damaged loader or table, or a table of another model, does not stop it. A lock, another chip, another length and a file that is not whole do. It refuses a backup that holds a half install. It gives what is in the backup, its day, whether inkswitch is in it, and that all that came since goes.
3. installer/web/src/work.rs: Work from the Plan and the typed yes. It owns the bytes, the Job and the Lead, so the page cannot change the list between two questions. next(answer) gives what the contract has, ranges() the one range, the whole flash. The address goes in as two words, and one function of the core makes its text, for the backup and for this. No error text has the address: a test.
4. web/reader/gate.js: the ranges, once, after the yes, whole sectors, blocks in order. The gate of tests/browser becomes this one with the mark of a test around it. web/reader/writer.js: pieces of 0x10000. Each is compared by the chip's MD5 first and written only if it differs, up to three times, and at the end the chip's MD5 of the whole range has to be right. So a second run after a cut writes what is left. The command line writes all of it: the same bytes are those of the flash afterwards.
5. web/page/restore.js and its drawing: give both files, see what is in them and what goes, type yes, progress, end. Offered where the backup is offered, and at the stops for a damaged reader and another table. After ISW-109 also at the stop for another model.
6. After a cut: the page is opened anew and given the same files. It joins a stub that still runs, waits before its first question, and names the way without USB: cable off, press Power, connect again. What a stop says comes from the state that the rules give, and before the first write it is that nothing was written.
7. web/build.mjs --untried builds installer/web with the feature, and is refused together with --public. The page shows it at its foot. A test shows that the normal build has no write: no Work in the rules, and no gate and no writer among its files.
8. Tests, first: Plan and Work in installer/web against a made reader, with a cut at each piece. The gate. The page with a made chip in Chromium and Firefox. The emulated chip: a backup of the page and one of the command line, a damaged loader, a cut and the page opened anew, and the flash equals the backup each time.
Order of the commits: the gate and the writer, the rules, the page, the emulated chip. One pull request.
Not in it: a write to a reader. That is ISW-92, and each run has the maintainer's own yes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Before it is built, ask the maintainer about contracts/rules-for-the-page.md: a row for the address of the reader and one for ready before the first write, so that the page cannot leave out either check. A row should also say what the page may do before it answers done: how often it tries a piece again, and that the chip's own sum of the whole range was right. And whether an ask carries bytes or names a source and a range in it. The same bytes in #6 are those of the flash afterwards: the command line writes all 16 MB in one call, and the page in pieces.

The loader does not say of which commit it is. Before the page writes it, a build on a computer has to refuse a loader that is not of its tree. tests/emulator/built.py knows how to see that.

What a stop tells an owner:
- A stop at the comparison before a write takes the state of that write. Before the table of a first install that is "may not start", of a reader that this run has not touched. Safe, but a wrong sentence to an owner: the page says it better.
- "Untouched" says nothing about whether the reader starts, if an earlier run was cut off. The page has to look at where the list begins.
- The words in Why::Failed come from whoever answers. The code in web/reader/ keeps the reader's address out of them, with a test.
- One object in installer/web owns the Job and its Lead, so the page cannot give another list between two questions.
- The address is compared as text. One function in installer/core makes that text from the chip's bytes, for the backup of the page and for the lead, so that a capital letter is never another reader.

Ask in the same question for a row for `Lists`: the releases of the projects, given by the page, and which file a slot holds if it was made for another model. The page has it since ISW-88.

Ask with it: whether "made for another model" is a refusal of the rules, in `Found`, or a finding of the page, as it is since ISW-88.

Changed in the plan after its review:
- The page skips nothing by itself. The rules ask for it piece by piece: compare a piece of 0x10000 bytes, and write that piece only if it differs. So each write that is asked for erases its own range first, as the contract says, and the contract stays as it is. This is in installer/core/src/lead/, beside the one write of a whole backup that the command line keeps, with its record of calls unchanged. At the end the rules compare the whole flash.
- States of a restore. Before the first write: this run wrote nothing, the page restarts the reader, and it says that the restore has to be run again if an earlier one was cut off, because then the reader may not start. From the first write to the last comparison: it may not start. The page then offers no restart and does none. It says to leave the reader on the cable and to open the page again with the same two files. After the end: it is as the backup has it, and the page restarts it. There is no state between, because the beginning of the backup may lie over slots of today, and nobody knows what such a reader starts.
- If the owner resets it in between all the same, a firmware may start and write its settings or otadata. The next run compares every piece, so it puts that right too. Tests: a cut in the first piece, in the table and in a late one, and a flash that was changed between two runs.
- The model. The address decides, as in the command line. A backup of this very reader is taken also if its description names another model than the picked one, and the page says so. One of another reader is refused also if the model is the same. A test for each.
- The note about a loader that is not of its tree is for the install, ISW-97. A restore writes the bytes of the backup and no loader of ours.

Taken into the plan from its second review:
- Order: from the beginning, as esptool. The loader, the table and otadata are in the first piece, so a cut leaves no loader only there.
- After a later cut the loader may start a firmware that was not reached yet, on the settings of the backup, and it would write to the card, which no backup has. So the page says before the yes and after a cut not to use the reader until the restore has ended.
- What is on the reader now goes. Before the yes the page says so and offers a new backup first. It does not ask for one, as the command line does not.
- If the reader's address cannot be read, the restore is refused, and the page names the command line.
- The guard opens for the whole flash, because that is what a restore writes. What keeps the normal build from writing is that it has no writer.
- Cases to try after a cut: half a frame, a block that was answered and not written, a begin while a write is open, a cable that is off while the stub waits to send, a sum while a write is open. A piece counts by the chip's sum and never by an answer.

Evidence, by criterion:
- 1, 3, 6, 8: docs/proofs/p10-browser-restore.md, in Chromium and in Firefox.
- 2, 5, 7, 10: web/test/restore.test.mjs and tests/browser/gate_test.mjs.
- 4: installer/core/tests/lead.rs cuts at each piece. The emulated chip is cut at three places, in two ways.
- 9: the page opened anew in both files, with a chip that goes on. The way without USB is in the text after a cut, and nobody tried it on a reader: ISW-92.
The normal build has no gate, no writer and no Work: a test holds that.

Changed after its review: only a restore that ended restarts the reader. After "Not now", another word than yes, or a refusal, nobody can see whether an earlier restore was cut off, so the page lets the reader go without a restart and says how to start it by hand. The stop at a damaged reader does the same in the build that can write. Left as it is: "Not now" at a reader that looks whole restarts it, also if a late part of an earlier restore is missing.
<!-- SECTION:NOTES:END -->
