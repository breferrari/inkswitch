---
id: ISW-97
title: Install from the page after one typed yes
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:58Z'
updated_date: '2026-12-30T21:25:43Z'
field_updated_at:
  status: '2026-12-30T21:25:43.826Z'
  assignee: '2026-12-30T20:00:01.785Z'
  content: '2026-12-30T21:25:43.826Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-91
  - ISW-93
  - ISW-96
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 83000
workflow_history:
  - at: '2026-12-29T22:10:01Z'
    status: To Do
  - at: '2026-12-30T20:00:01Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T20:48:50Z'
    checked: {ac: [1, 2, 3, 4, 5, 7, 8, 9, 10]}
  - at: '2026-12-30T21:25:43Z'
    from: In Progress
    status: Done
    checked: {ac: [6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
web/page/ and the objects Plan and Work in installer/web for set-up. Behind `untried`.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The list shows the flash as it will be, what changes, goes and stays, and names the files of the backup (FR-008)
- [x] #2 It says what was seen in an emulator only, never seen, or is newer than what was seen (FR-020)
- [x] #3 Nothing is written before the typed yes, and that yes covers the whole list
- [x] #4 Each write is compared with the chip's checksum (FR-010)
- [x] #5 The page and `inkswitch setup` leave the same flash (SC-003)
- [x] #6 It passes in Chromium and in Firefox, for each starting point of the draft
- [x] #7 Before the yes the page says what is known of the settings that the chosen two share, or that it is not known (FR-013)
- [x] #8 What the rules say of the anchor stands in the list before the yes
- [x] #9 Two versions of one firmware get two names, because the set-up refuses the same name twice, and the owner does not meet that refusal
- [x] #10 A previous version that nobody saw under inkswitch is said to be that before the yes (FR-020), and also that an older version may not read what a newer one saved, unless a try showed that it does
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
All of it only in the build with `untried`. The normal page stays as it is.

1. One connection from the backup to the last write. In this build the reader is not restarted after the backup is saved: "Choose the firmwares" goes on with the port open, and "Not now" restarts it. So no firmware runs in between, and the bytes that were saved are the ones the list is made from. The bytes go on to this step only after the save was confirmed. The normal build restarts it there, as today.
2. Rules, installer/web. `Check` makes a `Plan` for a set-up from the saved bytes and their description, the loader and the menu app of the page, and for each slot keep or a `File`, with names. It calls `setup::fits`, `setup::plan` and `setup::unsaved` and adds no rule. `Plan` stays one object of the contract, with a restore or a set-up in it.
3. `Plan` first leads a look (`lead::Look`): address, and the ranges that the list compares, by the chip's MD5. It has to find that nothing was written yet. Else it stops and writes nothing: going on after a cut is ISW-98.
4. `Work` leads the list with `lead::Lead`, which looks once more after the yes. What the page writes comes from `Work` by the source `list`, because the record, otadata and the table are made by the rules. A long write is given to the page in pieces of 0x10000 bytes, each erased, written and compared by the chip's MD5, with up to 3 tries, and then the rules compare the whole write once more. `ranges()` are the ranges of all writes joined, because the gate refuses two that lie on each other and a slot can be written twice.
5. What the list says before the yes, criterion by criterion:
   - #1: the slots as they are and as they will be, side by side, by applying the writes to the saved bytes. What goes, what stays, what is replaced (loader, table, end of the second slot), the names of the two files of the backup, and what is damaged and written over.
   - #2: for each slot by checksum: seen on a reader, seen in the emulator only, another file of a version that was seen, never seen, or newer than what was seen. If the file cannot tell, that it is not known. And what its own update does, with the mark on both slots.
   - #7: new data `[[shared]]` in profiles/releases.toml: two names, two versions, what is known, where it was seen, the proof. One entry now: CrossPoint 2.1.0 and CrossInk 2.1.0, from docs/two-firmwares-one-card.md. Any other pair: that it is not known, and that one may change what the other saved.
   - #8: what starts if it is cut off, by step, in words: the anchor with its name, and from where on it is a new firmware that never started on this reader. That a cut in the loader or the table needs USB, and then the restore of this page.
   - #10: said if the chosen version is lower than another one of that firmware that is on the reader or that was seen: nobody saw it, and an older one may not read what a newer one saved. A try that shows it does would be data, and there is none.
6. Names (#9). A function in installer/core gives a name for each slot: the kept name, or the one the file suggests. Two that are the same get their versions behind them, and if those are the same or not known too, "1" and "2". It keeps to 32 characters. The owner can change both in the list. A kept firmware without a name gets a field too.
7. Which one the menu begins on is not asked. A kept one that starts now, or else the first slot. The page says which. The maintainer said of such a choice that it adds friction.
8. The end. Done: restart, and how to reach the menu. Stopped: the state in the words of the rules, the reader is not restarted, and the way back is the restore of this page with the two files. Until ISW-98 the page does not offer to go on.
9. A loader that is not of this tree. web/build.mjs takes the images only if tests/emulator/built.py finds no reason against them, or if a file beside them, written by the CI job that built them, has their sums and this commit. Only --trial leaves that out, and the page says so.
10. Tests first. Rules: installer/cli/tests/page_setup.rs holds the page's writes against those of `inkswitch setup`, for each start and with cuts. Core: names, the words' data. Page: web/test/setup.test.mjs with the made chip. Emulated chip: tests/browser/emulated_setup_test.mjs, the page and `inkswitch setup` leave the same 16 MB, for the starts of the notes (stock alone, another alone, inkswitch with two), each with the first and the second slot running, in Chromium and Firefox. That the results start is what tests/emulator/setup.py shows already for the same bytes.

Files: installer/web/src/{plan,work,check}.rs split into a folder for set-up; installer/core/src/{names,releases}.rs; web/page/setup.js and setting.js (in WRITES of build.mjs); web/page/{choose,save,main}.js; web/reader/writer.js; profiles/releases.toml; .github/workflows/ci.yml.

For the maintainer, not blocking: the words of the list, with pictures. No contract or plan.md text is changed. If one has to be, it is proposed here first.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The starting points: a reader with the stock firmware alone, one with another firmware alone, and one with inkswitch and two firmwares. Each also with the second slot running.

From ISW-96: what the list says before the yes of a firmware's own update, and of where it was seen (FR-020), goes by the file: by its checksum, or by what it calls itself. It does not go by the name of the choice that the file was given for. Where the file cannot tell, the list says that it is not known.

Two versions of one firmware that the owner puts into both slots are there to stay: both slots get the mark of ISW-112, and each refuses its own update then.

CrossPoint's nightly has only a link: no list that the page may read has its checksum. The page cannot say whose file it is, so it comes in as one the owner vouches for. What FR-020 says before the yes matters most there.

Added to the plan after its review:
- To 1: every file is given and checked before the yes, and after the first write the page needs nothing from the network. If the port is lost or the tab is closed during the choice, the reader seems frozen: the page says so before, with how to start it by hand. For the first run on a reader: how long it stays answerable while idle, and whether it charges then.
- To 6: at 32 characters the name is cut, and never the part that tells the two apart. The same name twice, or an empty one, is said at the field before the yes.
- To 7, corrected: the menu begins on what setup::plan takes without a start, which is the kept firmware that starts now, or else the other kept one, also if it never started. Only with two new ones the rules want one named, and the page names the first slot. The tests hold it against inkswitch setup, with --start 1 in that case.
- To 5, shared settings: the entry says how it was seen. Tests: both orders of the pair, and a version beside it is not known.
- To 4: the joined ranges are a union, and a test tries an address between two of them. The last piece of a write is short where the write is, and the test says how the emulated chip erases. No piece is tried again after the next one began.
- To 9: --trial and --public stay apart. The file of the CI counts only with the commit that is built.
- To 8, a new visit after a cut: a test connects anew after a cut in each write. With a part of inkswitch on the reader the page offers the restore and no set-up. With inkswitch whole and a slot damaged the rules cannot tell a cut from a slot that was damaged before: then the page says that a cut looks like this, and leads to the restore with the backup from before first. A backup made now is named so that it is not taken for that one.
- Before the yes the page says to keep the computer awake and the page in front. A wake lock is used if both browsers give it under the page's policy.

Also added after the review:
- Names: a kept name stays as it is. Only the new one gets its version behind it, or both if both are new or both are kept. If the versions do not tell them apart, the slot does: (first) and (second). The check that they differ comes last, after the cut to 32 characters.
- The one that starts now is the one that otadata names, and the boot menu writes its choice there. So it is the one that the owner chose last.
- The look shows only the ranges that the list compares. Settings that a firmware wrote in between would not show. After a lost connection the page starts over and makes a new backup, and carries nothing over.
- Not now can be reached at each step before the yes, also when a download fails.
- A stop before the first write: the page says that nothing was written, offers no restore, and restarts the reader as Not now does, if it still answers.
- Shared settings: the entry says apart what was seen in the flash and what on the card, and where.
- The check of the loader holds for the normal build too, because that carries it as well.
- writer.js or gate.js changes: the restore cases on the emulated chip run again, and the proof names the commit. ISW-92 says that the files changed.
- The normal build restarts the reader after the backup, and a test of its own holds that.

Evidence, at 1d09214:
- 1: web/test/setup.test.mjs, first case: the slots now and afterwards, what changes, goes and stays, and the two files of the backup. installer/cli/tests/page_setup.rs, the_list_is_what_the_reader_gets: the list equals what the flash has afterwards.
- 2, 7, 10: page_setup.rs, the_list_says_what_is_known_of_the_two, and installer/core/tests/known.rs. What each firmware's own update does is said as well.
- 3: setup.test.mjs, without a yes nothing is written. The gate opens after the yes, with the ranges of the list alone.
- 4: setup.test.mjs, a write that arrives wrong is written again, and after three times it ends.
- 5: page_setup.rs, six starts with each choice, and the same six on the emulated chip in tests/browser/emulated_setup_test.mjs.
- 8: page_setup.rs, a_cut_leaves_what_the_list_says, at the first and the last piece of each write.
- 9: known.rs, and setup.test.mjs with two versions of one firmware.

Other than in the plan:
- Plan does not look at the reader before the list. The look after the yes compares it with the backup, and stops before the first write if it differs. A look before the list belongs to ISW-98.
- On a reader without inkswitch the new firmware goes first to a place where no slot begins yet. After a cut there it starts as before, and the page treats it as a reader that nothing happened to. A new backup and a new list go on from there.

6: docs/proofs/p11-browser-setup.md, and the page's tests in Chrome and Firefox in CI.
<!-- SECTION:NOTES:END -->
