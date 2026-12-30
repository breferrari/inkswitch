---
id: ISW-115
title: Let the boot menu write a slot that is marked as read-only
status: To Do
assignee: []
created_date: '2026-12-30T12:14:25Z'
labels:
  - waits
dependencies:
  - ISW-112
references:
  - specs/001-boot-menu/spec.md
ordinal: 101000
workflow_history:
  - at: '2026-12-30T12:14:28Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Waits for the yes of the maintainer to put-back or to updates in the menu, both off in the normal build.

With two firmwares both slots have the flag readonly (ISW-112). menu/ is built on ESP-IDF, which refuses the menu app's own write into a slot too. So what puts a firmware back from the card (ISW-17), and an update of a firmware from the card, need a way: esp_flash with its check off for this one app (CONFIG_SPI_FLASH_DANGEROUS_WRITE_ALLOWED or what 5.5.5 has), or a write below it.

An update without a computer: the owner puts the new file on the card, and the menu writes it into the slot of the same firmware, never into the other one.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The menu app writes a marked slot, and only the one that the owner named, in the emulator
- [ ] #2 back.py and put_back.py pass with the mark in the table
- [ ] #3 The setting that allows it is in menu/ alone, and the loader and the size limits stay
<!-- AC:END -->
