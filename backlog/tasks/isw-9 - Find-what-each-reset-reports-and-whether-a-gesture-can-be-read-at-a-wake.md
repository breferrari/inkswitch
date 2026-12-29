---
id: ISW-9
title: Find what each reset reports and whether a gesture can be read at a wake
status: To Do
assignee: []
created_date: '2026-12-27T22:53:59Z'
updated_date: '2026-12-29T10:19:13Z'
field_updated_at:
  content: '2026-12-29T10:19:13.648Z'
labels:
  - phase-1
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-7
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 9000
workflow_history:
  - at: '2026-12-27T22:54:01Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Proof P5. A test loader that logs the reset reason, the levels of Right and Power, and the time since reset, for: Power on a sleeping reader, the Reset button, a forced power-off and on, a restart after an update. Try Power held long and Right alone. Measure what the check adds to a start. Result in docs/proofs/p5-resets.md, and the gesture or none in profiles/xteink-x4-pro.toml (FR-001 to FR-003).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The note lists the reset reason for each way of starting
- [ ] #2 It says for each candidate gesture whether it can be read at a wake, and what it costs in milliseconds
- [ ] #3 The profile names the gesture, or says there is none
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of ISW-5: the chip gives reset reason 1 to a power-on, a brownout and the super watchdog. Look at what a nearly empty battery does on the reader.

From inkslate's review of ISW-26, to look at in the same try. Read in CrossPoint's main branch, not in its release:
- The shortest press of Power that wakes the reader, before inkswitch and with it. CrossPoint looks early in its start whether Power is still down, and goes back to sleep if not, unless click-to-wake is on. All that our loader adds before that asks for a longer press.
- The time of a wake, before and with inkswitch. Our loader checks the whole image. Arduino's builder has CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP on, so a loader sold with a reader may skip that check. If ours is slow, that option is the place to look.
- Whether 'off' by the Power button is a sleep, or cuts the power and so opens the menu each time.
- Whether anything is lost because the firmware holds its power rails later (GPIO1 by the SDK's name).

Correction, 2026-12-28, to the note about Arduino's builder: it does not apply to the first reader. The loader in its backup was built with ESP-IDF 6.1, apart from the firmware, which is on 5.5.5. It holds no log texts, so its serial output should not tell what it chose. That was not watched. Whether it skips the check of the image at a wake cannot be read from its texts, so the time of a wake before the install has to be measured. Both entries of otadata there have the state 'valid', which speaks for a loader with rollback, and does not prove it for this one.

From ISW-34, to look at in the same try: the shortest press that the menu sees on a reader, and whether a quick second press is lost there. In the emulator the menu saw each press of 42 ms or more and none below 18 ms, and by its code it takes a key as up only after three looks, 60 ms.

Seen on one reader on 2026-12-29: Reset alone turns it off and leaves the last picture, and Power then opens the boot menu. To try: hold Power, tap Reset, keep holding.

The start and the wake without inkswitch were not timed between the restore and the install of 2026-12-29. The next chance is the try of remove, ISW-21.

The time of a start and a wake is ISW-54 now, and holding Power through a Reset is ISW-59.

Seen on 2026-12-29: Reset tapped with a finger at Power opens the menu without another step, on one X4 Pro.
<!-- SECTION:NOTES:END -->
