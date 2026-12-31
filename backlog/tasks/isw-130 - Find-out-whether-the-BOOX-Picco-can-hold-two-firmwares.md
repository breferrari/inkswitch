---
id: ISW-130
title: Find out whether the BOOX Picco can hold two firmwares
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T14:44:41Z'
updated_date: '2026-12-31T16:01:56Z'
field_updated_at:
  status: '2026-12-31T16:01:56.016Z'
  assignee: '2026-12-31T15:44:27.583Z'
  content: '2026-12-31T16:01:06.405Z'
labels: []
dependencies: []
references:
  - specs/002-web-installer/research.md
  - docs/research/2026-12-30-x4c-and-x4-pro.md
decisions:
  - decision-30
ordinal: 114000
workflow_history:
  - at: '2026-12-31T14:44:43Z'
    status: To Do
  - at: '2026-12-31T15:44:27Z'
    from: To Do
    status: In Progress
  - at: '2026-12-31T15:56:29Z'
    checked: {ac: [1]}
  - at: '2026-12-31T15:56:33Z'
    checked: {ac: [2]}
  - at: '2026-12-31T15:56:36Z'
    checked: {ac: [3]}
  - at: '2026-12-31T15:56:38Z'
    checked: {ac: [4]}
  - at: '2026-12-31T15:56:41Z'
    checked: {ac: [5]}
  - at: '2026-12-31T16:01:06Z'
    checked: {ac: [6]}
  - at: '2026-12-31T16:01:56Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Research only. The maintainer asked for it on 2026-12-31. It builds nothing and adds no profile. The result is a note in docs/research/ with a source for each claim. specs/002-web-installer/research.md says that the Picco is not planned: its maker's boot region must not be touched, and no way back is documented. Since then a recovery project was found that has the maker's loader and recovery app: https://github.com/hersh-gupta/boox-picco-recovery. By its numbers there is one place for a firmware, 0xE70000 at 0xE0000, the maker's firmware 1.1.1 has 10,388,720 bytes, and CrossPoint 2.1.0 has 5,358,560: the two do not fit together. https://github.com/dbenjaminb/PiccoLoader keeps two copies of CrossPoint in that place. None of this was seen on a reader by this project.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The note says which pairs of firmwares fit beside the menu app, with the sizes and where they come from
- [x] #2 It says what the maker's loader and its recovery app do, and what is lost if they are replaced
- [x] #3 It says each way back, what it restores, and who tried it: a full backup, the recovery project, the maker's own reinstall
- [x] #4 It says what the menu app would need: panel, keys, touch, and the way into download mode
- [x] #5 It lists what has to be read from a real Picco first, with commands that only read, and says that such a file is private
- [x] #6 The maintainer decided whether the Picco gets a profile
<!-- AC:END -->
