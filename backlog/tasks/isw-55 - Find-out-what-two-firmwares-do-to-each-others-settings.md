---
id: ISW-55
title: Find out what two firmwares do to each other's settings
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:05Z'
updated_date: '2026-12-29T11:14:19Z'
field_updated_at:
  status: '2026-12-29T02:07:24.267Z'
  assignee: '2026-12-29T01:26:40.776Z'
  content: '2026-12-29T11:14:19.491Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 48000
workflow_history:
  - at: '2026-12-28T23:30:09Z'
    status: To Do
  - at: '2026-12-29T01:26:40Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T01:49:49Z'
    checked: {ac: [2, 3]}
  - at: '2026-12-29T01:53:13Z'
    from: In Progress
    status: Done
    checked: {ac: [1]}
  - at: '2026-12-29T02:07:24Z'
    from: Done
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both firmwares use the same nvs, littlefs and card. First case seen: CrossInk 2.1.0 takes over CrossPoint's settings.json on its first start, and the likely result is a Home button that does nothing (docs/proofs/two-firmwares-on-a-reader.md). Its clock was one hour off as well. Read in source which keys, files and folders CrossPoint, CrossInk and HA Paper read, write or erase, and whether one formats a partition that another uses. Then try it in the emulator with two of them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A page says for each pair what is shared, what is taken over and what is lost
- [x] #2 It says what an owner sets again, the Home button in CrossInk included
- [x] #3 If a firmware can erase what another saved, add says so before it writes
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Read the source of CrossPoint 2.1.0 and CrossInk 2.1.0: nvs, the data partition, each file under /.crosspoint. 2. Try what matters with both released files on one card in the emulator, and read the card after each step. 3. Write a page for owners and a proof. 4. Correct what add says before it writes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Look at both directions, since an owner goes back and forth, and at the reading progress and the caches of books, not only at settings: the same place was page 8 of 20 in one and 8 of 21 in the other. In nvs, look for a key with the same name and another meaning, the time zone first.

A known case from another project (docs/research/2026-12-29-launcher.md): Launcher keeps the Bluetooth pairings of its firmwares apart in nvs, because one that another firmware left there can make the next one crash at each start. Look whether CrossPoint and CrossInk both write pairings.

Done for CrossPoint 2.1.0 and CrossInk 2.1.0: docs/two-firmwares-one-card.md and its proof. The worst of it: once CrossInk has read a saved password (Wi-Fi, OPDS, KOReader sync), CrossPoint cannot use it. That is a difference between the two projects and not inkswitch's. Whether to tell them is the maintainer's to decide. HA Paper was not looked at, so criterion 1 is open for the pairs with it.

HA Paper 0.3.1 was read after all: it shares nothing with the other two. What it misses under inkswitch is a task of its own.

Held for the maintainer: the contract's line on add, the README's line, and the part on passwords.

CrossInk's issue is about the passwords alone, as the maintainer wants it. That its What's New comes back is on the page, and was also seen on the reader.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-29T02:07:22Z

> The page names a fault between CrossPoint and CrossInk in public, and changes what add is bound to say. (a) Tell both projects first, with an issue in the maintainer's name, and merge PR 54 after that. Recommended: they can fix it, and an owner is helped more by a fix than by a page. (b) Merge now. (c) Merge without the part on passwords.

Answered 2026-12-29T11:14:18Z

> Tell CrossInk alone, then merge: the change is on its side, and CrossPoint reads its own form. Reported as uxjulia/CrossInk#1077. The maintainer, 2026-12-29.
<!-- SECTION:QUESTIONS:END -->
