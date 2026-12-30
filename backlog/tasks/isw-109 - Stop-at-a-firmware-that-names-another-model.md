---
id: ISW-109
title: Stop at a firmware that names another model
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-30T03:47:51Z'
updated_date: '2026-12-30T19:24:01Z'
field_updated_at:
  status: '2026-12-30T19:24:01.699Z'
  assignee: '2026-12-30T16:25:41.182Z'
  content: '2026-12-30T19:24:01.699Z'
labels:
  - phase-3
  - US1
milestone: 002-web-installer
dependencies:
  - ISW-89
references:
  - specs/002-web-installer/spec.md
  - docs/research/2026-12-30-x4c-and-x4-pro.md
documentation:
  - doc-2
ordinal: 95000
workflow_history:
  - at: '2026-12-30T03:47:54Z'
    status: To Do
  - at: '2026-12-30T16:25:41Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T16:41:20Z'
    checked: {ac: [1, 2, 3, 4, 5, 6]}
  - at: '2026-12-30T19:24:01Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For FR-004 and "Connect" in plan.md. Added after the maintainer approved the list of tasks, so it is not built before the answers to its questions. The page finds a firmware for another model today by the checksum of a release on GitHub. Xteink's firmware, CrossPoint's nightly and its forks are not in that list, but carry a mark with the model they were built for. The marks would be data in profiles/models.toml and the search in installer/core, with no model named elsewhere (principle V). The slots are read whole already. Whether the stop is a finding of the page or a refusal of the rules is row 6 of question 1 on ISW-90, and a new refusal in Check is a row of the contract. The question about the reader stays: a mark tells about the firmware and not about the reader. What the command line prints does not change without the maintainer's yes. Checked against the note in docs/research.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A slot whose firmware has the mark of another known model stops the page, and it says which slot and which model
- [x] #2 A firmware without a mark, or with the mark of the chosen model, changes nothing, and the page does not call it proof
- [x] #3 A mark that lies across two pieces of the read is found
- [x] #4 The marks are data, with where each was seen
- [x] #5 The task says what counts as a mark, and a test has a firmware with two marks, and one with a model's name only in a text
- [x] #6 A file that an owner gives is refused if it has the mark of another known model, also when GitHub did not answer
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. What is a mark: a text that the data gives, in the app of a slot or of a file, with no letter, digit, _ or - right before or behind it. ESP32S3_X4_CLA_Licorice is therefore none, and neither is a model's name in a sentence.
2. profiles/models.toml: [[model.marks]] with the text and the file it was seen in. Only what was seen in a file: Xteink's two, and CrossPoint's for the X4 Pro, X4C, A4, Sticky, PaperMono, E-INK4, ePaper 3.97 and Picco. Not the X4, X3 and OnePage: their chip is refused before. The Picco is never shown, and its mark counts all the same.
3. installer/core/src/marks.rs: marks(text) reads them, and refuses one text for two models. made_for(image, marks) gives the models whose marks are there. another(image, marks, model) gives another model only if the mark of the chosen one is not there too: a firmware for both is none for another.
4. overview.rs has the bytes of each slot whole, however they were read, so a mark over two pieces is found. Slot gets for_another. picked.rs refuses a file with it, before the list of GitHub is asked.
5. installer/web: Check has the refusal other-model from the mark as well as from the checksum. The reason names the slot and the model.
6. What the stop shuts, by the answer to question 1: choosing and installing. The backup stays open for both ways of finding it. The page shows the stop with a button for the backup, and after it no way to the choice.
7. The command line prints and refuses nothing new.
8. Tests: marks.rs on made images (two marks, a mark behind a letter, a longer name, a name in a sentence, a text for two models), page.rs over the pieces that the page reads, the page in the browser. The data against the 18 real files by a script that is not kept.
Proposed for the maintainer, because the contract does not say it: the rows Check and File, and the sentence under Connect in plan.md.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Looked at on 2026-12-30: dsn device of dessen-cli tells readers apart by chip and, for one model, by the partition table. It cannot tell the X4C from the X4 Pro, so the mark in the firmware stays the best that is known. The same mark can be looked for in a file that an owner gives: a file with the mark of another model could be stopped even if it is in no list. That is a proposal, for the maintainer.

Looked for on 2026-12-30 in the ten files of CrossPoint 2.1.0 and the six of CrossInk 2.1.0, by GitHub's checksums, and in Xteink's two packages: each CrossPoint and CrossInk file has one mark, CROSSPOINT-BOARD-V1:<board>;, of its own board. Each package of Xteink has its own model's and not the other's. Xteink's X4C app has a list of short names of other models (X4TL, x4_pro) too, so a short name is no mark.

Proposed:
- contracts/rules-for-the-page.md, Check: 'With `Lists`, also the refusal of a reader that holds a firmware made for another model' becomes 'Also the refusal of a reader that holds a firmware made for another model, by a mark in it, and with `Lists` by its checksum. The backup stays open then'.
- File: behind 'Also refused is a version that was not seen to work': ', and a firmware with the mark of another model'.
- plan.md, Connect: 'Then the page stops.' becomes 'Or it has the mark of another model in it. Then nothing can be chosen, and the backup stays open.'

Changed from the plan while it was built: only what stands behind a mark counts, not what stands before it. In CrossInk's file for the X4 and X3 a byte that is no zero stands right before the mark. The image ends where its own header says, so what is behind it in the slot is not searched.
The 19 real files were put through the search and through the refusal of a file, by a script that is not kept: the X4 Pro's are taken, the others with this chip are refused by the name of their model, those with another chip by the chip.
The stop names the model of the firmware, the picked one and the text that was found, because the page cannot know which of the two is wrong. It says what to do in both cases. After it the reader can be connected again with another pick.
What stays open is the backup. The page has no restore yet: ISW-91 brings it, and has to allow it after this stop. A reader with a wrong firmware in one slot cannot have it replaced by the page.
Proposed for ISW-91 and the maintainer: whether the page may later replace exactly that slot.

Evidence. 1 and 3: connect.test.mjs, 'a firmware with the mark of another model stops it', with a mark over the end of a piece of 0x40000 bytes, in a browser. 2: the same test with this model's mark, and marks.rs. 4: profiles/models.toml, and docs/research/2026-12-30-x4c-and-x4-pro.md. 5: marks.rs, overview.rs and picked.rs in installer/core. 6: choose.test.mjs, 'a file with the mark of another model is refused, whether GitHub answered or not'.
Open before the end: the three proposed texts, which the maintainer has to approve.

Proposed for the maintainer with the three texts, the words on the page if the pick was right: 'If it is, that firmware is the wrong one for it. This page can't replace it. Put the right one on with its maker's installer, then come back.' Nobody tried the command line on such a reader, so the page does not name it.

The maintainer approved the three texts and the words on the page on 2026-12-30. The texts are in contracts/rules-for-the-page.md and plan.md. This changes what the page did before: the backup stays open also after a stop by checksum.
Still open, and for ISW-91 or later: a maker's installer may leave the other slot as it is. Then the page stops again, and names that slot. Proposed for the maintainer: whether the page may later replace exactly that slot.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T03:49:18Z

> Is this wanted, and what does the stop shut? A reader with another model's firmware on it needs the way back most. (a) It stops only what would write because of the chosen model: install, add, update. A backup, and the restore of a backup of this same reader, stay. (b) It stops everything, as the stop by checksum does today. Recommended: yes, and (a) for both stops.

Answered 2026-12-30T11:19:43Z

> Asked on 2026-12-30 whether to build both checks, the mark in a slot and the mark in a file that the owner gives, with backup and restore left open. The maintainer said that it is a start, and that it can be made better. Read as yes to (a), and they were told so.
<!-- SECTION:QUESTIONS:END -->
