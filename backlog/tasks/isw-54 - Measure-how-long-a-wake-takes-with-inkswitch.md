---
id: ISW-54
title: Measure how long a wake takes with inkswitch
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:29:59Z'
updated_date: '2026-12-29T11:51:12Z'
field_updated_at:
  status: '2026-12-29T11:41:01.345Z'
  assignee: '2026-12-29T00:32:03.520Z'
  content: '2026-12-29T11:51:12.979Z'
labels: []
milestone: 001-boot-menu
dependencies: []
decisions:
  - decision-14
ordinal: 47000
workflow_history:
  - at: '2026-12-28T23:30:04Z'
    status: To Do
  - at: '2026-12-29T00:32:03Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T00:50:31Z'
    checked: {ac: [3]}
  - at: '2026-12-29T09:50:21Z'
    from: In Progress
    status: To verify
    checked: {ac: [2]}
  - at: '2026-12-29T11:41:01Z'
    from: To verify
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Our loader checks the whole image at each start, a wake included. Nobody has timed it. Time a wake with an open book, in both firmwares, with inkswitch and without. If it costs time that a reader notices, look at CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP: what it skips, and what then happens to a damaged image. ISW-9 is about the reset reasons and the gesture. This one is about time.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer decided whether a wake skips the check
- [x] #2 A wake starts a slot that was checked before without reading its whole image, and every other start reads it
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The time without inkswitch comes from a try of remove (ISW-21), or from a restore made for it with the owner's yes.

The way that is built. ESP-IDF v5.5.5 keeps its own note for a quick wake in RTC memory on this chip: bootloader_utility.c line 522, bootloader_common_get_rtc_retain_mem_partition(). A hosted firmware may use that memory, and the way goes past our order. So the loader wraps bootloader_load_image and calls ESP-IDF's bootloader_load_image_no_verify at a wake, by one bit in the word of the crash count. The plan has the rules.
An update of a slot from the menu (ISW-17) and the choice of the other slot go through a restart, which checks the whole image. A way to start a slot without a restart (ISW-57, ISW-60) has to take the bit away.
To try on a reader, in this order, before a new loader is written to it: with the loader that is on it now, in both firmwares and with the same open book, film the sleep and the wake three times, and count how many of ten short presses of Power wake it. Film the sleep with a picture of the owner and with the plain sleep screen. Then the same with the new loader. The loader does not run when a firmware goes to sleep.

In the emulator: an image that is damaged in the sleep starts at the wake, is refused at the next restart, and after a crash the menu opens and says that it does not start. With an empty register the wake refuses it. With the condition for the bit taken out of the loader, that last case fails, so it does test the bit. An update that sleeps before it is confirmed is undone at the wake. keys.py 49 of 49, run.py 22 of 22. The loader has 19,792 bytes of its 32 KB, 320 more than before.
Not measured: any time on a reader.

After the review: the loader does not write a firmware's own word back. The damage in the test is inside a segment now, and not in the hash behind it. If the cable is on at a wake on the reader, read the serial log too: the time from the loader's first line to the firmware's first line is what the films cannot give.

The maintainer decided on 2026-12-29 that a wake needs no check: decision-14. Open is the time on a reader: the notes above say what to try.

The times before are in docs/proofs/two-firmwares-on-a-reader.md: 2.7 to 3.1 s from the press to the first change on the screen. The new loader is on the reader since 2026-12-29, and the maintainer finds the wake quicker in both firmwares. Open: the same film with the new loader.

The maintainer dropped the measurement on 2026-12-29: no numbers are needed, the improvement on the reader is stark. So criterion 1, to write down the times, is taken out. No time with the new loader was measured.

The maintainer decided on 2026-12-29 that FR-002 needs no measurement either: they judge the time of a start by using a reader. FR-002, SC-003 and the plan say so now. The number for a switch, SC-002, stays.
<!-- SECTION:NOTES:END -->
