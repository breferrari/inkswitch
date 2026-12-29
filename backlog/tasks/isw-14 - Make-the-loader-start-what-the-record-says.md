---
id: ISW-14
title: Make the loader start what the record says
status: Done
assignee: []
created_date: '2026-12-27T22:54:11Z'
updated_date: '2026-12-29T11:54:40Z'
field_updated_at:
  status: '2026-12-29T11:54:40.402Z'
  assignee: '2026-12-28T09:14:33.754Z'
  content: '2026-12-29T11:54:15.744Z'
labels:
  - phase-2
  - US1
milestone: 001-boot-menu
dependencies:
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
  - at: '2026-12-28T09:09:14Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T09:14:19Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 2, 4, 5]}
  - at: '2026-12-29T11:54:40Z'
    from: To verify
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: the override of the main component. Reads reset reason, record and otadata, and starts a slot or the menu app, as 'What happens at a start' in plan.md has it, cases 2 and 3. Fits 32 KB. No display, card or network (Principle VII, FR-016).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, a wake starts the chosen slot and a reset starts the menu app
- [x] #2 The image is under 32 KB, checked in CI
- [x] #3 In the emulator, with no record and no menu partition, the loader starts the slot that otadata names
- [x] #4 In the emulator, with no record, no menu partition and an empty or invalid otadata, the loader starts the first slot
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The maintainer said on 2026-12-28: go on in the emulator, the reader is the last check. So ISW-9 no longer comes first. What it finds on a reader corrects this. Criterion 3 stays for the reader, so the task ends in To verify.

1. common/: isw_start_choose(), a pure function with tests on a computer. In: the kind of start, the menu's note, the record's mode, the slot otadata names, whether there is a menu. Out: the menu or a slot.
   - no menu partition: the slot of otadata, else the first slot
   - a wake: the slot of otadata, else the menu
   - a wake that is not by the timer, with the mode Always ask: the menu (FR-001)
   - a restart with the menu's note: the slot of otadata, else the menu
   - every other start, a brownout and a crash included: the menu (FR-003)
2. The menu's note: a magic value in RTC_CNTL_STORE0_REG, which ESP-IDF v5.5.5 lists as reserved and does not use. It outlives a software reset. The loader clears it at every start, and takes it only after a software reset.
3. bootloader/: a table that is damaged means no record. If the chosen slot does not start, the menu does, and never the other firmware without a word: the loader hides the other slot from ESP-IDF's search when there is a menu.
4. menu/: no screen yet. It waits a set time, leaves the note, and starts the slot of otadata if there is one. ISW-16 puts the screen on it.
5. tests/emulator: a reset opens the menu, a wake does not, criteria 1, 4 and 5, a slot that does not start opens the menu, Always ask at a wake by a key and by the timer.
6. plan.md: Always ask covers a wake too, as FR-001 has it. As plan.md is now, both modes do the same. README: what the loader does.
Not here: counting failed starts and noticing an update (ISW-15).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-5 and the review of ISW-12: the loader does not write the record on a wake, or a sector wears with every sleep. ESP-IDF's own fallback starts another slot without telling anybody, so our rules come before it (docs/proofs/p6-emulator.md).

To settle here: what the loader does when a record of a later version is found, alone or beside ours (decision-5). The reviews' reading is to open the boot menu, which says so.

From the review of ISW-5: decide what a brownout does, because it looks like a power-on and would open the boot menu on a nearly empty battery. bootloader_utility_load_boot_image() tries other slots by itself when the one it is given does not start, so our choice has to replace that and not come before it.

From ISW-13 and its review: isw_table_read() names a fault and still gives out the partitions that are good. Decide what the loader does with an odd table: it must still start something (principle II). Reading the record is 8 KB of flash at each start, a wake included, so its time belongs to what is measured on a reader.

From the review of ISW-13: a table that is damaged has to mean "no record" once the loader acts on it, not "what was read before the damage". The loader takes the flash's size from the last byte of the chip's id, which is a convention and no rule. The X4 Pro of docs/proofs/p1-read-restore.md answers 4018, so 0x18 and 16 MB, on 2026-12-28. Another chip is unverified: log the byte when the record cannot be read.

From ISW-27: that criterion is what lets remove be cut between the table and the loader. ISW-21 and ISW-20 build on it.

From the review of ISW-27, a suggestion and no condition: if the table cannot be read, the loader could try the image at the first slot's place from its build settings. Then only a cut inside the write of the loader needs USB. It costs bytes.

Changed from the plan, on the maintainer's word of 2026-12-28: the boot menu opens only after a full power cycle or a reset, there is no setting for it, and sleep goes back to the book. So a restart by software starts the chosen slot, which is also how the menu app starts it, and the note in a register is not needed. From the reviews: the other slot is the last try, not no try. ESP-IDF's own function still reads otadata. Rollback is off in our loader, as it was: whether the shipped loader has it on is not known, and ISW-15 has to settle it, because an image marked as new then ends differently.

Seen in the emulator only: 12 of 12 cases, and 7 checks of isw_start_order() on a computer. The loader is under 32 KB.

To try on a reader, with ISW-7: criterion 3, twenty starts, and the reset reason of the Reset button, a power cycle, the installer's reset and a wake by Power.

From ISW-29: the loader no longer reads the record, the flash chip's id or a table of its own. That closes the notes here on the 8 KB read at each start, on the size byte of the chip's id, on a damaged table and on a record of a later version, which the menu app handles. ESP-IDF still reads the table and otadata. Criterion 3 is open as before.

Seen on a reader on 2026-12-28, see docs/proofs/install-on-a-reader.md: a wake by Power goes back to the firmware, and the menu opened after Reset and Power were pressed. Whether Reset alone does it was not seen. Criterion 3, twenty measured starts, is still open.

On 2026-12-29 Reset alone did not open the menu on the reader: it turns it off, and Power then opens it. Still open is criterion 3 only. The way to time it is in ISW-54, and the reset reasons are in ISW-9.

The maintainer decided on 2026-12-29 that a start needs no measurement: they judge it by using a reader (FR-002). So criterion 3, twenty starts on a reader, is taken out. No start was measured.
<!-- SECTION:NOTES:END -->
