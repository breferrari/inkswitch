---
id: ISW-113
title: Try the chip's flash regions and their lock on a real ESP32-S3
status: To Do
assignee: []
created_date: '2026-12-30T10:50:56Z'
updated_date: '2026-12-30T10:54:18Z'
field_updated_at:
  content: '2026-12-30T10:54:18.570Z'
labels:
  - phase-5
  - waits
milestone: 002-web-installer
dependencies: []
references:
  - docs/research/2026-12-30-keep-one-firmware-from-the-other.md
  - tests/chip/flash_regions.py
ordinal: 99000
workflow_history:
  - at: '2026-12-30T10:50:58Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for a spare ESP32-S3, which is expected in the first week of January 2027. Not the maintainer's own reader.

The ESP32-S3 can take the right to write away from a region of the flash, and lock that, by its manual. If it holds, the loader can keep any firmware from writing the other slot, whatever it was built with. In eink-qemu the registers only keep what is written to them: the region stopped nothing and the lock did not hold, so the emulator cannot answer it.

First tests/chip/flash_regions.py, in download mode. It shuts a region for reading, and looks whether the chip still reads it. It sends no write and no erase of the flash, and touches no fuse. Then, only on the spare one, a write and each kind of erase on an empty sector.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 It is written down whether a shut region is really not read and not written
- [ ] #2 It is written down what the lock freezes, and which resets open it: over USB, by a firmware's own restart, by deep sleep, by the Reset button
- [ ] #3 It is written down what a firmware sees at a refused write
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Each run on the spare one needs the maintainer's go. The second half writes and erases its flash, and needs a yes of its own.
<!-- SECTION:NOTES:END -->
