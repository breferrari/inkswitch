---
id: ISW-15
title: Make the loader notice an update and count failed starts
status: Done
assignee: []
created_date: '2026-12-27T22:54:13Z'
updated_date: '2026-12-28T10:22:53Z'
field_updated_at:
  status: '2026-12-28T10:15:02.016Z'
  assignee: '2026-12-28T10:15:02.016Z'
  content: '2026-12-28T10:22:53.848Z'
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
decisions:
  - decision-8
  - decision-9
ordinal: 15000
workflow_history:
  - at: '2026-12-27T22:54:15Z'
    status: To Do
  - at: '2026-12-28T09:49:54Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T10:14:43Z'
    checked: {ac: [1, 2]}
  - at: '2026-12-28T10:15:02Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: cases 4 and 5 of plan.md. otadata or an image differs from the record: start what otadata names, and note that the layout changed. Three failed starts in a row: the menu app (FR-006, FR-014).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, after a simulated update the next reset opens the menu app with the layout marked changed
- [x] #2 An app that crashes three times in a row, each time within 60 seconds of its start, leads to the menu app at the fourth start, and other restarts do not count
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

From mind's review of the plan, to build with it:
- The rollback option is the loader's only. esp_ota_set_boot_partition() writes the state NEW in an app that is built with it, and UNDEFINED without (set_new_state_otadata() in ESP-IDF v5.5.5). The menu app is built without it, so its choice is never on trial. A compile-time check in menu/ keeps it so.
- One more case in the emulator: choose in the menu, start, restart, reset by hand, and the chosen firmware is still the one that starts.
- data-model.md says that byte 14 is unused, and that the record grew on 2026-12-28 while no reader had one: after the first install a change of its size needs a new version.
- That the shipped loader has the option is a conclusion from comparing builds. plan.md marks it unverified, and no byte or listing of that loader goes into the repository.
- The proof note says that watchdog resets were tested on a computer only.
- FR-006 does not define a failed start. Whether three crashes within 60 seconds each is what it means is put to the maintainer, and criterion 2 follows the answer.

From inkslate's review of the plan, to build with it:
- The note of a crash counts only with PANIC, INT_WDT or TASK_WDT. BROWNOUT leaves one too and does not count: test it. The loader checks the top bit and both copies, and never clears the note.
- A start by the menu app while the entry in otadata is PENDING_VERIFY: the loader would abort it and start the other slot, although the menu says otherwise. So the menu app first sets that entry back to NEW, and the image gets its trial again. NEW is 0 and PENDING_VERIFY is 1, so this clears one bit and erases nothing. The test names the slot that starts.
- menu/sdkconfig.defaults says that the rollback option is off. In the emulator, after a choice the entry's state is UNDEFINED, and a firmware that never confirms still starts after two restarts.
- Not counted: a firmware that hangs before it stops the RTC watchdog of the bootloader. That reset clears STORE0 and the clock too. Reset by hand opens the menu. plan.md says which loops are counted.
- 60 seconds by the nominal rate of the slow clock, which is good enough here.
- For a crash loop the menu says 'keeps crashing', not 'does not start': a book that is broken may be the cause.
- The menu app notices an update, so the owner learns of it when the menu opens next. FR-014 says 'at the next start', and that is put to the maintainer.

Changed after a second look by inkslate, in place of the point on PENDING_VERIFY above:
- The menu app sets the entry back to NEW only when the owner chose that slot with a key. With no key it leaves the entry alone, and the loader goes back to the other slot. The list marks that slot from the beginning as the one that starts by itself, and says that the update was not confirmed.
- The write goes to the state's place in esp_ota_select_entry_t, and only if the entry's sequence and CRC are right.
- Once an entry is ABORTED, choosing that slot writes a new one with the state UNDEFINED: accepted for good, on the owner's word, without a trial. plan.md says so.
- ESP-IDF marks each PENDING_VERIFY entry as ABORTED at a start, also the one that does not count. The test that reads otadata back expects that.
- Emulator cases: Reset in an unconfirmed update, once without a key and once with the new image chosen. Each names what starts.

Built. 29 checks of the count on a computer, 23 cases with keys and 12 of starts in the emulator. The loader is 20752 bytes of 32768. FR-014 says that an update's damage is detected at the next start; here the menu app detects it when it opens. The maintainer's yes to that is open, and the pull request waits for it.

The maintainer said yes on 2026-12-28: an overwritten firmware is named when the menu opens next. FR-014 says so now.
<!-- SECTION:NOTES:END -->
