---
id: ISW-14
title: Make the loader start what the record says
status: To Do
assignee: []
created_date: '2026-12-27T22:54:11Z'
updated_date: '2026-12-28T08:37:24Z'
field_updated_at:
  content: '2026-12-28T08:37:24.035Z'
labels:
  - phase-2
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-9
  - ISW-12
  - ISW-13
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-7
ordinal: 14000
workflow_history:
  - at: '2026-12-27T22:54:13Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: the override of the main component. Reads reset reason, record and otadata, and starts a slot or the menu app, as 'What happens at a start' in plan.md has it, cases 2 and 3. Fits 32 KB. No display, card or network (Principle VII, FR-016).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, a wake starts the chosen slot and a reset starts the menu app
- [ ] #2 The image is under 32 KB, checked in CI
- [ ] #3 On a reader, twenty starts add no more than the plan's number, written down
- [ ] #4 In the emulator, with no record and no menu partition, the loader starts the slot that otadata names
- [ ] #5 In the emulator, with no record, no menu partition and an empty or invalid otadata, the loader starts the first slot
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-5 and the review of ISW-12: the loader does not write the record on a wake, or a sector wears with every sleep. ESP-IDF's own fallback starts another slot without telling anybody, so our rules come before it (docs/proofs/p6-emulator.md).

To settle here: what the loader does when a record of a later version is found, alone or beside ours (decision-5). The reviews' reading is to open the boot menu, which says so.

From the review of ISW-5: decide what a brownout does, because it looks like a power-on and would open the boot menu on a nearly empty battery. bootloader_utility_load_boot_image() tries other slots by itself when the one it is given does not start, so our choice has to replace that and not come before it.

From ISW-13 and its review: isw_table_read() names a fault and still gives out the partitions that are good. Decide what the loader does with an odd table: it must still start something (principle II). Reading the record is 8 KB of flash at each start, a wake included, so its time belongs to what is measured on a reader.

From the review of ISW-13: a table that is damaged has to mean "no record" once the loader acts on it, not "what was read before the damage". The loader takes the flash's size from the last byte of the chip's id, which is a convention and no rule. The X4 Pro of docs/proofs/p1-read-restore.md answers 4018, so 0x18 and 16 MB, on 2026-12-28. Another chip is unverified: log the byte when the record cannot be read.

From ISW-27: that criterion is what lets remove be cut between the table and the loader. ISW-21 and ISW-20 build on it.

From the review of ISW-27, a suggestion and no condition: if the table cannot be read, the loader could try the image at the first slot's place from its build settings. Then only a cut inside the write of the loader needs USB. It costs bytes.
<!-- SECTION:NOTES:END -->
