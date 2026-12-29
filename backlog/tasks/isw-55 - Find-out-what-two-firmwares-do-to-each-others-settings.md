---
id: ISW-55
title: Find out what two firmwares do to each other's settings
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:05Z'
updated_date: '2026-12-29T01:26:40Z'
field_updated_at:
  content: '2026-12-29T01:06:28.388Z'
  status: '2026-12-29T01:26:40.776Z'
  assignee: '2026-12-29T01:26:40.776Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Both firmwares use the same nvs, littlefs and card. First case seen: CrossInk 2.1.0 takes over CrossPoint's settings.json on its first start, and the likely result is a Home button that does nothing (docs/proofs/two-firmwares-on-a-reader.md). Its clock was one hour off as well. Read in source which keys, files and folders CrossPoint, CrossInk and HA Paper read, write or erase, and whether one formats a partition that another uses. Then try it in the emulator with two of them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A page says for each pair what is shared, what is taken over and what is lost
- [ ] #2 It says what an owner sets again, the Home button in CrossInk included
- [ ] #3 If a firmware can erase what another saved, add says so before it writes
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Look at both directions, since an owner goes back and forth, and at the reading progress and the caches of books, not only at settings: the same place was page 8 of 20 in one and 8 of 21 in the other. In nvs, look for a key with the same name and another meaning, the time zone first.

A known case from another project (docs/research/2026-12-29-launcher.md): Launcher keeps the Bluetooth pairings of its firmwares apart in nvs, because one that another firmware left there can make the next one crash at each start. Look whether CrossPoint and CrossInk both write pairings.
<!-- SECTION:NOTES:END -->
