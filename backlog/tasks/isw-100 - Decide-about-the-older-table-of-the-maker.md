---
id: ISW-100
title: Decide about the older table of the maker
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:10:08Z'
updated_date: '2026-12-30T06:38:42Z'
field_updated_at:
  status: '2026-12-30T06:31:01.686Z'
  assignee: '2026-12-30T06:31:01.686Z'
  content: '2026-12-30T06:38:42.985Z'
labels:
  - phase-7
milestone: 002-web-installer
dependencies:
  - ISW-93
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
  - docs/research/2026-12-30-older-table-of-the-x4-pro.md
ordinal: 86000
workflow_history:
  - at: '2026-12-29T22:10:10Z'
    status: To Do
  - at: '2026-12-30T06:31:01Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T06:38:41Z'
    checked: {ac: [1]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A reader that shipped with the partition called `spiffs` keeps that table, and install refuses it today. The maintainer decides whether it is taken. Before the page goes public: until then SC-001 holds only for readers with the newer table.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A note says what differs between the two tables, from sources
- [ ] #2 The maintainer's decision is recorded
- [ ] #3 If it is taken: install and the page take it, and the emulator shows it with cuts
- [ ] #4 If not: the refusal says why in an owner's words
<!-- AC:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T06:38:42Z

> Some X4 Pro were sold with a partition table in which one small partition is called spiffs and not littlefs. Its type differs too, and nothing is moved. May install and the page take such a reader? (a) Yes, and it gets the same table as every other reader with inkswitch, so the name becomes littlefs. The stock firmware 26102901 kept its data that way in the emulator. No older stock version was tried with the new name, and the readers with the older table are the ones most likely to run one. What is reported is that those versions keep only a README there. restore and remove bring the old name back. (b) Yes, and the old name stays: inkswitch then has two tables, and each try has to be made with both. (c) No, until somebody with such a reader tried it. The refusal then says why. Recommended: (a), first behind untried, because no one here has such a reader. Behind untried nobody has tried it yet: that needs an owner of such a reader, and until one is found only the emulator says that it works.
<!-- SECTION:QUESTIONS:END -->
