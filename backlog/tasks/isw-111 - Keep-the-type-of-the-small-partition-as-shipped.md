---
id: ISW-111
title: Keep the type of the small partition as shipped
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-30T06:41:21Z'
updated_date: '2026-12-30T11:55:58Z'
field_updated_at:
  status: '2026-12-30T11:55:58.365Z'
  assignee: '2026-12-30T10:29:07.839Z'
  content: '2026-12-30T11:55:58.365Z'
labels: []
dependencies: []
references:
  - specs/001-boot-menu/spec.md
ordinal: 97000
workflow_history:
  - at: '2026-12-30T06:41:23Z'
    status: To Do
  - at: '2026-12-30T10:29:07Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T11:55:58Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
profiles/xteink-x4-pro/partitions.csv gives the partition littlefs the type spiffs (0x82). The reader that was read, and the maker's package, have the type littlefs (0x83) there: docs/research/2026-12-30-older-table-of-the-x4-pro.md. plan.md of 001-boot-menu says "as shipped, not moved", so it was a slip and no decision.

Why it matters: CrossPoint 2.1.0 looks for that partition by the type 0x82, whatever its name. As shipped with the newer table it does not find it. Under inkswitch it does, and leaves it alone only because 80 KB is too little for it. A later version that needs less would erase there, and the stock firmware keeps its known Wi-Fi networks in it. Nothing went wrong so far.

A new table is not all of it. A reader that has inkswitch already has the old type, and check knows a table only if it is exactly the one of the profile. So both have to be known as ours, and update writes no table today.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer's answer to question 1 is recorded
- [x] #2 If it is changed: install writes 0x83, check still knows a reader with 0x82 as ours, and each command works on both, tested
- [x] #3 If it is changed: the stock firmware, CrossPoint and CrossInk start under the new table in the emulator
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Which commands write the table: install and setup on a reader as sold, from the profile, and remove, from the saved original. add, update and setup on a reader with inkswitch have no such write, and restore writes back what the backup has. installer/core/tests/earlier_type.rs holds that from a reader with 0x82, with a run that goes on after a cut in each write. A reader with 0x82 keeps it.

The whole flags word of a partition is read now. A table with a flag that inkswitch did not set is not known as its own.

That the stock firmware keeps its known Wi-Fi networks in the small partition: x4pro-emu at 7df1a46, docs/stock-licorice.md.

In the emulator, with 0x83, chosen in the boot menu and started for 25 seconds: CrossPoint 2.1.0 shows its home screen, CrossInk 2.1.0 its news, Licorice 26102901 its first start. No crash, and the table stayed. CrossPoint and CrossInk wrote nothing to the small partition, Licorice wrote to it. Not seen on a reader.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T06:41:24Z

> inkswitch's table gives the small partition of the stock firmware another type than the reader had: 0x82 in place of 0x83. The firmwares can see that. May it go back to 0x83? (a) Yes, for each new install. A reader that has inkswitch already keeps 0x82 and works as before, and the commands know both. (b) Yes, and update writes the new table there too, which is one more write that a cut can hit. (c) Leave it as it is: nothing is known to go wrong today. Recommended: (a), before the page goes online, because each new install makes one more reader with the other type.

Answered 2026-12-30T10:29:09Z

> The maintainer said on 2026-12-30 that the table should come out right from the sources and the emulator. They did not name a letter. (a) is how that was read, and they were told so: 0x83 for each new install, and the commands know both.
<!-- SECTION:QUESTIONS:END -->
