---
id: ISW-15
title: Make the loader notice an update and count failed starts
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:13Z'
updated_date: '2026-12-28T09:53:36Z'
field_updated_at:
  status: '2026-12-28T09:49:54.994Z'
  assignee: '2026-12-28T09:49:54.994Z'
  content: '2026-12-28T09:53:36.138Z'
labels:
  - phase-2
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-14
  - ISW-8
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 15000
workflow_history:
  - at: '2026-12-27T22:54:15Z'
    status: To Do
  - at: '2026-12-28T09:49:54Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: cases 4 and 5 of plan.md. otadata or an image differs from the record: start what otadata names, and note that the layout changed. Three failed starts in a row: the menu app (FR-006, FR-014).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, after a simulated update the next reset opens the menu app with the layout marked changed
- [ ] #2 An app that never confirms leads to the menu app at the fourth start
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
**A crash loop.** No hosted firmware tells us that it started well, so the loader counts crashes and not starts.
1. common/isw_crash decides, with tests on a computer: from the reset reason, ESP-IDF's note of a crash, the slot, the clock and the last count, it gives the new count and whether the menu goes first. The loader only reads and writes the registers.
2. A crash is a software reset whose note (RTC_CNTL_STORE6) says panic or watchdog, or a reset by a watchdog. The note is not read after a sleep, because the register then holds something else.
3. It counts if it comes within 60 seconds of that slot's start. The third in a row opens the menu app, which already says that the firmware does not start, and waits. Any other start sets the count to 0: by hand, a wake, a restart that was asked for, another slot, a later crash.
4. The count, the slot and the time of the start are in RTC_CNTL_STORE0, with a mark. ESP-IDF calls it reserved and does not use it. Nothing is written to the flash. If a firmware does use it, the mark is wrong and the count starts again, so at worst the menu does not open by itself, as today. Byte 14 of the record is then unused.

**The rollback of an update.** Turn on CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE.
5. The loader the reader shipped with seems to have it: its code tests an otadata state for 1 at two places, as our build does with the option and does not without it. HA Paper asks for it. Without it we take a protection away.
6. When the menu goes first, the loader reads otadata without ESP-IDF's function, which would mark a new image as tried although only the menu ran, and the next start would then drop the update.

**An update.** The menu app finds it, not the loader, because it already compares the SHA-256 of each slot, and a restart after an update goes on without the menu (ISW-14).
7. When a slot holds an image that the record does not know, the menu app sets layout_changed and keeps the name of what was there, for ISW-17. That name needs 32 bytes more in the record, in C, in Rust and in the test data. No reader has a record yet, so its version stays 1.

**Tests in the emulator:** a crash at every start, two crashes and then a good start, a crash after 60 seconds, an update that is confirmed, one that is not, and Reset pressed right after an update. A stuck Left or Right key must not move the selection for ever: fixed here, from the review of ISW-16.

**Tried already, in the emulator:** after abort() the note, STORE0 and the clock are kept. A firmware that hangs with interrupts off was not reset there within 25 seconds, so the watchdog resets are tested on a computer only.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-5 and the review of ISW-12: the loader does not write the record on a wake, or a sector wears with every sleep. ESP-IDF's own fallback starts another slot without telling anybody, so our rules come before it (docs/proofs/p6-emulator.md).

From ISW-14: a restart by software goes on with otadata's slot, so an update finishes without the boot menu. A firmware that crashes at every start never reaches the menu by itself until the count of this task is there. The Reset button does open it. Settle the rollback: CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE is off in our loader.

From the review of ISW-16: a changed otadata alone is not an update, because the menu app writes it too, and a cut may come before the record. An update is a changed SHA-256 in a slot. The menu app already gives such an image its name and version, and writes otadata_seen with each record. It does not touch layout_changed.

Criterion 2 says 'never confirms'. A hosted firmware cannot confirm to us, so the plan counts crashes instead. Its text changes with the yes to the plan.
<!-- SECTION:NOTES:END -->
