---
id: ISW-66
title: Keep the screens and settings of HA Paper under inkswitch
status: To Do
assignee: []
created_date: '2026-12-29T01:53:07Z'
updated_date: '2026-12-29T11:38:10Z'
field_updated_at:
  content: '2026-12-29T11:38:10.077Z'
labels:
  - finding
milestone: 001-boot-menu
dependencies: []
references:
  - docs/two-firmwares-one-card.md
ordinal: 59000
workflow_history:
  - at: '2026-12-29T01:53:11Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
HA Paper 0.3.1 keeps its screens and settings in a LittleFS partition called userdata (128 KB), and its web console in one called www (3.25 MB). inkswitch's table has neither, so HA Paper starts with its defaults each time and shows its fallback page. Read in its source, not tried. A partition of its own would change the table on a reader that has inkswitch, and the 80 KB called littlefs is the only data partition there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 What HA Paper loses is seen in the emulator, with a screen saved and a restart
- [ ] #2 The maintainer chose between a change of the table, a note in add and on the page, and leaving it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The README offers room for the largest firmware known for the X4 Pro. If that is HA Paper, the page should say beside it what HA Paper does not find.

Seen in the emulator on 2026-12-29, with two settings changed on the display and a reset: they last with HA Paper's own table, and are back to the defaults with inkswitch's. docs/proofs/released-firmware-in-the-emulator.md has it, from pull request 60. Criterion 1 stays open for the saved screen: it is saved from the web console, which needs a network. By HA Paper's source it is in the same partition as the settings.

Room: the table is full, no byte is free. Behind the record are littlefs with 80 KB and coredump with 112 KB, 192 KB together. HA Paper's own table gives userdata 128 KB and www 3,328 KB, and each slot 6,400 KB; ours has 7,808 KB for each slot. Two firmwares that want a partition of the same name would share it.

Room for a table made for the two firmwares that the owner chose, reckoned from the released files and not tried: CrossInk 2.1.0 and HA Paper 0.3.1 in slots of 5,760 and 4,288 KB, with www (3,328 KB) and userdata (128 KB), leave 2,112 KB of the 16 MB. Two equal slots beside those partitions would have 6,080 KB each. To solve: a firmware's own update writes into the other slot, which may be smaller than it needs; two firmwares may want a partition of the same name; and another pair later means another table, so a full backup, both firmwares moved, and what is in a partition carried over or lost.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-29T04:07:37Z

> What should inkswitch do for HA Paper, whose settings and screens do not last under our table? (a) Name it: add says so before it writes, and the page for owners has it. No reader changes. Recommended for now. (b) Add userdata, 128 KB: each slot gets 64 KB smaller, and a reader that has inkswitch needs a restore and a new install. HA Paper's settings and screens last then, and its web console still shows the fallback page. (c) Add www too, 3.25 MB: each slot gets about 1.7 MB smaller. (b) is cheapest before others have inkswitch, so it belongs before the first release if it is wanted at all.

Answered 2026-12-29T11:22:53Z

> I think what will solve this is our own web installer offering options at some point. Or do you see any ohter way? I'm afraid using other web installers would just break things.
<!-- SECTION:QUESTIONS:END -->
