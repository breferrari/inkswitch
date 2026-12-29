---
id: ISW-60
title: Say how a firmware can hand over to the other one
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:33Z'
updated_date: '2026-12-29T11:51:11Z'
field_updated_at:
  status: '2026-12-29T11:51:11.972Z'
  assignee: '2026-12-29T01:04:57.571Z'
  content: '2026-12-29T11:51:11.972Z'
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
  - at: '2026-12-29T01:11:14Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 2, 3]}
  - at: '2026-12-29T11:51:11Z'
    from: To verify
    status: Done
    checked: {ac: [4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A firmware's own restart goes back to the same firmware and never opens the menu. A firmware that wants a button for the other slot could write otadata with esp_ota_set_boot_partition() and restart. Whether the loader and the menu then take that for an update is not known. No hosted firmware has to do this (principle I): it is an offer to those who want it.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, a test app starts the other slot that way, and the menu does not call it an update, or the page says that it does
- [x] #2 docs/for-firmware-makers.md says how, and whether an app can open the menu
- [x] #3 The test app does it with esp_ota_set_boot_partition() and by writing otadata by hand, and one that does not confirm itself is among the cases
- [x] #4 The maintainer decided what the loader and the menu promise about it, because FR-019 names only a power cycle and a reset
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

Five cases in keys.py, no change to the loader or the menu. Handing over with ESP-IDF's function and with an otadata of its own: the other firmware starts, comes back after its sleep, and the menu calls neither an update. As a firmware built with ESP-IDF's rollback does it: the other one is undone at its next start, a wake included, and the menu says so. That state was written by the test app by hand, as ESP-IDF v5.5.5 sets it (esp_ota_ops.c line 117). Naming the factory partition: otadata is erased, and the menu opens at each start until the owner chooses.
Open is criterion 4 alone. The page says that it is no promise yet.

Which state the released firmwares write and how they meet it, read in source, not run. CrossPoint 2.1.0 writes otadata itself, with the state NEW (src/network/OtaBootSwitch.cpp line 65), and has Arduino's confirmation at its start. CrossInk does the same, but confirms itself later, once it runs well (src/platform/PendingFirmwareBoot.cpp). arduino-esp32's libraries are built with the rollback on. So between these two a hand-over would be on trial and would be confirmed. Neither has such a button.
For the maintainer, beside the question: any app can empty otadata with one call, by naming the factory partition. The menu then opens at each start, and after five minutes without a key it sleeps. Should it start the firmware used last instead, as after a power-on? The record knows which that was. And if an app should ever be able to open the menu, the loader's own word in RTC_CNTL_STORE0 could carry that wish for one start, without otadata. It would be a promise to every firmware, for good.

One way it ends badly with these two: a hand-over to CrossInk, or an update of it by CrossPoint, and then a sleep or a restart before CrossInk has confirmed itself. The next start is then the firmware from before. That is the case "does not confirm it" in keys.py.

The maintainer's answer (b) was given on the board and confirmed in words on 2026-12-29. The page has the promise now.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-29T01:11:15Z

> What do the loader and the menu promise to a firmware that hands over to the other one? (a) Nothing: the page says what happens now, and that it may change. (b) An entry with the state UNDEFINED starts the other firmware and is never called an update, kept by the cases in keys.py. Recommended is (b): it costs nothing, and a button in one's own firmware would need no Reset.

Answered 2026-12-29T11:23:24Z

> B

Decision: decision-19 <!-- promotion: 7aeec383-cff4-4d4c-a8dc-248a5ae8a130 -->
<!-- SECTION:QUESTIONS:END -->
