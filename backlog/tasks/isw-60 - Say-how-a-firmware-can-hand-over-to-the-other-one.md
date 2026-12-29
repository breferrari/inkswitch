---
id: ISW-60
title: Say how a firmware can hand over to the other one
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:33Z'
updated_date: '2026-12-29T01:04:57Z'
field_updated_at:
  content: '2026-12-29T01:04:57.571Z'
  status: '2026-12-29T01:04:57.571Z'
  assignee: '2026-12-29T01:04:57.571Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 53000
workflow_history:
  - at: '2026-12-28T23:30:37Z'
    status: To Do
  - at: '2026-12-29T01:04:57Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A firmware's own restart goes back to the same firmware and never opens the menu. A firmware that wants a button for the other slot could write otadata with esp_ota_set_boot_partition() and restart. Whether the loader and the menu then take that for an update is not known. No hosted firmware has to do this (principle I): it is an offer to those who want it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, a test app starts the other slot that way, and the menu does not call it an update, or the page says that it does
- [ ] #2 docs/for-firmware-makers.md says how, and whether an app can open the menu
- [ ] #3 The test app does it with esp_ota_set_boot_partition() and by writing otadata by hand, and one that does not confirm itself is among the cases
- [ ] #4 The maintainer decided what the loader and the menu promise about it, because FR-019 names only a power cycle and a reset
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. Two orders for the test app: "hand" calls esp_ota_set_boot_partition() for the other slot and restarts, "raw" writes otadata by hand and restarts. A third, "menu", names the factory partition.
2. Cases in keys.py: both ways start the other slot, and the menu at the next power-on names both as before, with no update and nothing displaced. The firmware that takes over does not confirm itself: by hand and by the function. A sleep right after it. The factory partition: what then opens, at a restart and at a wake.
3. Write what was seen in docs/for-firmware-makers.md, as what happens now and not as a promise. The promise is criterion 4, for the maintainer.
No change to the loader or the menu. If a case shows a fault, it becomes a task.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To find out, from the review: with rollback on, a firmware that does not confirm itself is undone at its next start, a wake included. An app that names the factory partition makes ESP-IDF erase otadata, and the menu may then open at every start: the page has to warn of that.
<!-- SECTION:NOTES:END -->
