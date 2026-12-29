---
id: ISW-60
title: Say how a firmware can hand over to the other one
status: To Do
assignee: []
created_date: '2026-12-28T23:30:33Z'
updated_date: '2026-12-28T23:35:15Z'
field_updated_at:
  content: '2026-12-28T23:35:15.555Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 53000
workflow_history:
  - at: '2026-12-28T23:30:37Z'
    status: To Do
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

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To find out, from the review: with rollback on, a firmware that does not confirm itself is undone at its next start, a wake included. An app that names the factory partition makes ESP-IDF erase otadata, and the menu may then open at every start: the page has to warn of that.
<!-- SECTION:NOTES:END -->
