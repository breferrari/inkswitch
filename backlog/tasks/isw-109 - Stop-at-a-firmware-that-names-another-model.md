---
id: ISW-109
title: Stop at a firmware that names another model
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-30T03:47:51Z'
updated_date: '2026-12-30T16:25:41Z'
field_updated_at:
  content: '2026-12-30T11:19:45.653Z'
  status: '2026-12-30T16:25:41.182Z'
  assignee: '2026-12-30T16:25:41.182Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For FR-004 and "Connect" in plan.md. Added after the maintainer approved the list of tasks, so it is not built before the answers to its questions. The page finds a firmware for another model today by the checksum of a release on GitHub. Xteink's firmware, CrossPoint's nightly and its forks are not in that list, but carry a mark with the model they were built for. The marks would be data in profiles/models.toml and the search in installer/core, with no model named elsewhere (principle V). The slots are read whole already. Whether the stop is a finding of the page or a refusal of the rules is row 6 of question 1 on ISW-90, and a new refusal in Check is a row of the contract. The question about the reader stays: a mark tells about the firmware and not about the reader. What the command line prints does not change without the maintainer's yes. Checked against the note in docs/research.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A slot whose firmware has the mark of another known model stops the page, and it says which slot and which model
- [ ] #2 A firmware without a mark, or with the mark of the chosen model, changes nothing, and the page does not call it proof
- [ ] #3 A mark that lies across two pieces of the read is found
- [ ] #4 The marks are data, with where each was seen
- [ ] #5 The task says what counts as a mark, and a test has a firmware with two marks, and one with a model's name only in a text
- [ ] #6 A file that an owner gives is refused if it has the mark of another known model, also when GitHub did not answer
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Looked at on 2026-12-30: dsn device of dessen-cli tells readers apart by chip and, for one model, by the partition table. It cannot tell the X4C from the X4 Pro, so the mark in the firmware stays the best that is known. The same mark can be looked for in a file that an owner gives: a file with the mark of another model could be stopped even if it is in no list. That is a proposal, for the maintainer.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T03:49:18Z

> Is this wanted, and what does the stop shut? A reader with another model's firmware on it needs the way back most. (a) It stops only what would write because of the chosen model: install, add, update. A backup, and the restore of a backup of this same reader, stay. (b) It stops everything, as the stop by checksum does today. Recommended: yes, and (a) for both stops.

Answered 2026-12-30T11:19:43Z

> Asked on 2026-12-30 whether to build both checks, the mark in a slot and the mark in a file that the owner gives, with backup and restore left open. The maintainer said that it is a start, and that it can be made better. Read as yes to (a), and they were told so.
<!-- SECTION:QUESTIONS:END -->
