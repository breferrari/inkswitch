---
id: ISW-66
title: Keep the screens and settings of HA Paper under inkswitch
status: To Do
assignee: []
created_date: '2026-12-29T01:53:07Z'
updated_date: '2026-12-29T02:07:21Z'
field_updated_at:
  content: '2026-12-29T02:07:21.059Z'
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
<!-- SECTION:NOTES:END -->
