---
id: ISW-112
title: Keep a firmware from writing over the other one
status: To Do
assignee: []
created_date: '2026-12-30T10:29:09Z'
updated_date: '2026-12-30T10:46:46Z'
field_updated_at:
  content: '2026-12-30T10:46:46.345Z'
labels:
  - phase-5
milestone: 002-web-installer
dependencies:
  - ISW-111
references:
  - specs/001-boot-menu/spec.md
  - specs/002-web-installer/spec.md
  - docs/proofs/stock-update-in-the-emulator.md
  - docs/research/2026-12-30-keep-one-firmware-from-the-other.md
ordinal: 98000
workflow_history:
  - at: '2026-12-30T10:29:12Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ESP-IDF has a flag readonly for a partition (bit 1 of the flags, PART_FLAG_READONLY). esp_partition_write and esp_partition_erase_range then answer ESP_ERR_NOT_ALLOWED. With it on app0 and app1 in our table, a firmware's own library refuses to write either slot, and no firmware is changed.

Tried on 2026-12-30 in eink-qemu 0.12.2 with XT Licorice 26102901 in slot 2 and CrossPoint 2.1.0 in slot 1, one run each, with the same taps:
- System font from the card: without the flag 0x10000 to 0x210000 was written. With it nothing in that slot, and the screen says 'Install failed'.
- Update from the card: without the flag CrossPoint was replaced. With it nothing changed, and the screen says 'Install failed. The current system was not changed'.

The cost: an update from inside a firmware is refused too, over Wi-Fi as well. It would have replaced the other firmware. An owner updates with inkswitch add.

Read, not tried: CrossPoint 2.1.0 and CrossInk 2.1.0 write a slot with the same functions, or with esp_ota_begin. Code that calls esp_flash_write itself would pass. A firmware built with an ESP-IDF that does not know the flag would pass too.

The menu app writes a slot when it puts a firmware back from the card (behind a build switch), so that needs another way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer's answer to question 1 is recorded, and the spec says it
- [ ] #2 In the emulator neither the stock firmware, CrossPoint nor CrossInk changes the other slot, with a font or an update, and each starts and sleeps as before
- [ ] #3 install, add, remove, update, restore and check work with the flag, also on a reader with the table from before
- [ ] #4 A cut at each write leaves a reader that starts
- [ ] #5 The guide says how a firmware is updated then
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To settle before anything promises it:
- The flag holds a firmware only if its ESP-IDF knows it, and only through the partition functions. Try each firmware and version, and say no more than was seen.
- back.py and put_back.py with the flag: the menu app writes a slot too.
- Whether the loader and the table tool of ESP-IDF accept the flag on an app slot, with the line that says it.
- What a firmware does after the refusal: otadata, the next starts, and the stock firmware's note that its font has to come back.
- One new table for this and ISW-111, and one answer on readers that have inkswitch already.
- Principle IV of the constitution, and the promise about updates in the spec: a firmware could no longer update itself.

Way around for updates, to be worked out: the owner puts the new file on the card, and the menu app writes it into the slot of the same firmware, never into the other one. The menu app has the writing from the card already, behind a build switch (ISW-17). To find out: how it knows that the file is a newer version of that firmware, what a cut leaves, since the old version is overwritten, and what an owner does without a computer. A download over Wi-Fi goes straight into the slot, so it stays refused.

Second way around, from the maintainer's idea to use the card in place of the other slot. A live relay of the writes is not possible as far as is known (being checked): the firmware writes the flash with its own code, and reads a font through the flash's memory map. Turned around it may work: a checked copy of each firmware lies on the card. A firmware updates itself into the other slot as usual, and at the next power-on the menu writes the displaced one from the card into the slot that was left. The menu app has that already, behind a build switch (ISW-17, docs/proofs/put-back-in-the-emulator.md). Then the slots stay writable only while such a copy is known to be good, and are read-only otherwise. Open: the stock firmware's system font stays in the other slot for good, so it does not fit this way.

What was read and tried so far is in docs/research/2026-12-30-keep-one-firmware-from-the-other.md. CrossPoint 2.1.0 and CrossInk 2.1.0 were tried with the flag too: both refuse their update from the card, and the other slot stays. New and not proven: the chip's own flash regions with a lock, set by the loader. That needs an ESP32-S3 to try.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T10:29:22Z

> When should the two slots be read-only for the firmwares? (a) Once two firmwares are on the reader. With one firmware and an empty slot, its own update works as before, into the empty slot. (b) Always. (c) Never, and only a warning. Recommended: (a). With (a) and (b) an update from inside a firmware is refused, and the owner updates with inkswitch add. With (a), add sets the flag and remove takes it away, so both write the table.

Answered 2026-12-30T10:32:06Z

> (a), by the maintainer on 2026-12-30: yes, once two firmwares are on the reader. And find ways around it for updates, so that a firmware still gets new versions without breaking itself or the other one.
<!-- SECTION:QUESTIONS:END -->
