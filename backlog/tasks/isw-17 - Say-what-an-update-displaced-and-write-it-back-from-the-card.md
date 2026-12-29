---
id: ISW-17
title: Say what an update displaced and write it back from the card
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:18Z'
updated_date: '2026-12-29T10:25:57Z'
field_updated_at:
  status: '2026-12-29T01:17:04.085Z'
  assignee: '2026-12-28T20:53:24.525Z'
  content: '2026-12-29T10:25:57.726Z'
labels:
  - phase-3
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-16
  - ISW-15
  - ISW-10
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 17000
workflow_history:
  - at: '2026-12-27T22:54:20Z'
    status: To Do
  - at: '2026-12-28T20:53:24Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T01:16:36Z'
    checked: {ac: [1, 2]}
  - at: '2026-12-29T01:17:04Z'
    from: In Progress
    status: To verify
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: when the layout changed, name the displaced firmware and offer to write it from its copy in /inkswitch/ on the card into the slot the updated firmware left. Without a copy, name the installer command (FR-014, decision-2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, after a simulated update the menu names the displaced firmware and restores it from the card
- [x] #2 Without a copy it names the command and writes nothing
- [ ] #3 On a reader, after a real update of the hosted firmware both start again, written down
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
In the emulator, behind a switch of the build. The maintainer says yes to the merge.

1. The file: /inkswitch/<file name>.bin. The file name is made from the name in the record: ASCII letters in lower case and digits stay, each run of anything else becomes one "-", none at the ends. "HA Paper" is ha-paper.bin. One rule in common/ and in installer/core, tested against the same data. A name that leaves nothing has no file. install and add print the file name at their end, and warn if both firmwares would get the same one.
2. When there is a third row, "Put <name> back": the record is ours and says that a firmware was displaced; no update is on trial; the slot to write is not the one that starts, and is empty, damaged, or has the same name in the record as the one that starts, so nothing else is lost. If the one that starts has no name, only an empty or damaged slot counts; the file is there and its header is an app for this chip that fits. This is one function in common/. The card is looked at only when the rest holds, so no other opening switches its power.
3. The row is never marked at the opening and never starts by itself. Power on it reads the whole file and checks it, then says the version found in the file and which firmware goes. Nothing is written yet. Power again is the yes. Left or Right goes back. The full check is not done at the opening, because it reads the whole file and would hold up each start.
4. The record keeps the name of what was overwritten and not its hash, so the menu cannot say whether the file is the same version. It shows the name and the version from the file, and never says that it is the one that was there. A new format of the record is not worth it for that.
5. The order: check the file and the chip's revisions, with ESP-IDF's own function; erase; write and compare all but the first 4 KB; write the record with the name, version and hash of the file for this slot, "displaced" still set; write the first 4 KB and compare; write the record with "displaced" cleared. Without the record before the header, a cut after the header would leave an image that the record does not know, and it would get the name of the updated firmware. At an opening, a displaced name that a whole slot has again is cleared in the record itself, with a write of the record and none of the slot. So a firmware that is put back and damaged later is not called overwritten. otadata stays.
6. The screen: "Checking", then the question, then "Putting <name> back. Do not switch off.", then the result or why not. Without a copy, the message names the file that is missing and `inkswitch add`.
7. The message stays until the firmware is back or another is added. The maintainer is asked.
8. Principle III: the press is the yes. The backup before the first write is the one of install, which makes no record without it. restore --other-reader is the gap, and is ISW-39. Principle II: the way back from a write that ends badly is the same row again, or add on a computer. Both were tried in the emulator, with a cut at each step.
9. The switch: ISW_PUT_BACK, off in the menu app of a release until ISW-10 has the time and the battery on a reader, and the maintainer has answered on exFAT and the asserts. It takes the place of the trial's build. The row and its words in menu/main are behind it too, and CI looks for them by function and by text. CI builds both, and goes on looking that the one without has no code for the card. The trial's orders stay for tests only, in a build of their own.
10. Tests first. The test data of the file name has a name that leaves nothing, one of 32 letters, two that give the same file, and ones that begin with a dot or a dash. Each on a computer and in the emulator: a cut after the record and before the header, where the row is offered again and works; a cut in the header; a cut in the record's own write, after which the older record counts; a file whose header fits and that is not whole, which ends in a sentence and the menu as it was, with nothing erased. C tests for the rule of the row, the file name, the third row in isw_menu and the end of "displaced"; the same names in Rust. back.py: a simulated update, then the row by keys, with FAT32 and exFAT; a cut at each write, with the names right after each; no copy; another version; an update on trial, where the row must be missing, and a planted fault that takes that rule out; a file for another chip revision. keys.py and install, add, remove, chip as far as they are touched. Pictures of each screen for the maintainer.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of ISW-15: after a rollback, the slot that the updated firmware left is in use again by its old version. The restore must know that case and not write over it.

From ISW-15: the record holds the name of the displaced firmware, and layout_changed says that there is one. This task clears both after the firmware is back or the owner gives it up. Until then the menu names it at each opening.

From ISW-35: add writes no copy to the card, because a reader in download mode does not reach it, and nothing reads such a copy yet. So this task also decides how a copy gets into /inkswitch/, under which name, and who writes it, such as the owner on a computer. Until then the way back for a firmware that was written over is add again, from the computer.

From the review of PR 30: a firmware with a version rule in profiles/firmwares.txt whose text is not found has its whole image read at each opening of the menu. If that is too slow on a reader, let the rule say how far to look.

From ISW-47, before the menu of a release gets the code for the card:
- It fits only with CONFIG_COMPILER_OPTIMIZATION_ASSERTIONS_SILENT, for the whole menu app. A failed assert on a reader then stops the program without a text that says which one. The maintainer should know that before it is chosen.
- A question for the maintainer: does exFAT need a licence from Microsoft here? And do the cards that are sold with this reader come with exFAT? Cards above 32 GB usually do, so with FAT alone the menu may refuse the cards of many owners. Neither was looked up yet.

Also from the review of ISW-47: decide whether the menu checks the chip's revisions itself before it erases a slot. Neither the installer nor ISW-47 does, and here the old image is gone when the loader refuses the new one. The menu can read the chip's fuses. And say in what state the card's power (GPIO 5) is left at a start and at a sleep.
On exFAT: FatFs's application note (elm-chan.org/fsw/ff/doc/appnote.html, read on 2026-12-28) calls exFAT a patent of Microsoft, and says that a commercial product may need a licence, depending on where it goes.

The copy on the card is only as trustworthy as everything that can write to the card, a dessen app in CrossPoint included. The menu checks that the file is whole, and shows its version, but not where it came from. The proof has to say so.

Built, behind ISW_PUT_BACK, which is off in the normal build. plan.md has how it works, under 'How a firmware is put back'.
Not as planned: install and add do not print the name of the file yet. While the row is off in a normal build, they would promise something that is not there. The rule is in installer/core, tested against the same data as in common/, for the day the row is switched on.
A question that the panel could not draw took Power for a yes, and would have written over a slot. Found when the display was changed (ISW-53). Now no picture means no yes, and put_back.py has the case.
The lost key press: on the emulator's fast clock, the 30 seconds of the menu pass in about one second on the computer. A script that comes that late presses into a firmware that has started already, and leaves the same log as the failed runs. Pressed late on purpose, it happens each time. put_back.py runs on a clock no faster than a reader's now. keys.py still uses the fast clock and could meet the same.
Size: 275,840 bytes of 516,096 with the row, 258,928 without.
The asserts need not be silent any more: it fits in 516 KB with their texts.

docs/proofs/put-back-in-the-emulator.md has the runs and the screens. Criterion 3 needs a reader, a menu app built with ISW_PUT_BACK, and the maintainer's yes for each write: update one firmware from its own menu, look at what the boot menu says, and put the other one back from the card.

From the review of PR 52: the revision of the chip's fuses is compared too, a library's name is not shown in the question, and the words name the computer and the folder. For the maintainer to look at first: the last screen in the proof. The file calls itself something else, the menu says so in a line, and a yes gives the slot the name of the missing firmware. Sizes now: 276,128 bytes with the row, 259,072 without.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-29T01:16:38Z

> How does the copy get onto the card? (a) The owner copies it by hand to /inkswitch/<name>.bin, and the menu names the file. Recommended: inkswitch cannot reach the card of a reader that it installs to. (b) Another way, such as an app or a website that prepares the card.

Answered 2026-12-29T10:25:30Z

> (a). The maintainer, 2026-12-29.

Decision: decision-15 <!-- promotion: d8c0c32d-858e-4745-b45d-6b22f5b9c0b2 -->

### Q2

Asked 2026-12-29T01:16:39Z

> How long does the menu say that a firmware was overwritten? (a) Until it is back or another one is added. Recommended: it is told at each opening, and the row stays in reach. (b) Until the owner has seen it once.

Answered 2026-12-29T10:25:33Z

> (a). The maintainer, 2026-12-29.

Decision: decision-16 <!-- promotion: 9bf97409-7f7f-4acf-b73d-e78bb579fd0e -->

### Q3

Asked 2026-12-29T01:16:41Z

> Does the menu read exFAT cards? (a) Yes. Recommended: cards above 32 GB usually come with it. FatFs's own note says that a commercial product may need a licence from Microsoft. (b) FAT32 alone, and the menu says so.

Answered 2026-12-29T10:25:35Z

> (a). The maintainer, 2026-12-29.

Decision: decision-17 <!-- promotion: 712966b5-985d-477c-820e-d7754a0e0184 -->
<!-- SECTION:QUESTIONS:END -->
