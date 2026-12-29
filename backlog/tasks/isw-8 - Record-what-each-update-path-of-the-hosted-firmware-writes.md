---
id: ISW-8
title: Record what each update path of the hosted firmware writes
status: To Do
assignee: []
created_date: '2026-12-27T22:53:57Z'
updated_date: '2026-12-29T16:32:48Z'
field_updated_at:
  content: '2026-12-29T16:32:48.355Z'
labels:
  - phase-1
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-7
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 8000
workflow_history:
  - at: '2026-12-27T22:53:58Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P3. With the loader of P2 on the reader: before and after an update over Wi-Fi and one from the card, read the flash and compare. Which slot, what in otadata, anything outside its partitions. Result in docs/updates/, one file per firmware (FR-014, Principle IV).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 For each update path the note lists every range of flash that changed
- [ ] #2 It says whether anything outside the firmware's own partitions and otadata was written
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From inkslate's review of ISW-26, read in CrossPoint's main branch: Power held together with Down at a wake enters a recovery mode, whose comment speaks of a second app slot to flash into. What it writes was not read. Under inkswitch that slot is the other firmware.

From the review of ISW-36, read in CrossPoint's source at 2.1.0 (src/network/OtaBootSwitch.cpp): its updates from the card and over the network write the slot and otadata themselves, without esp_ota_set_boot_partition(). The new entry has the state 'new', so the loader puts it on trial. Its header says why: on the X4 and the X3 the check of the running ESP-IDF refused their image because of the fuse block's revision. inkswitch's loader and its menu app have that check. On an X4 Pro read the revision of the fuse block and compare it with what the image asks for, 0 to 1.99 in 2.1.0.

docs/updates.md has what the three firmwares' sources say, read and not tried (ISW-22). What a reader shows goes there, in place of a file for each firmware in docs/updates/. To look at first: CrossPoint's installer in a browser over inkswitch. By its source it writes only the slot that does not start, and otadata.
<!-- SECTION:NOTES:END -->
