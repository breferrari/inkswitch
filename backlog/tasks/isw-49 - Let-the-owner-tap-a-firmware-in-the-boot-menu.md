---
id: ISW-49
title: Let the owner tap a firmware in the boot menu
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-28T21:55:26Z'
updated_date: '2026-12-29T15:16:44Z'
field_updated_at:
  status: '2026-12-29T03:04:19.341Z'
  assignee: '2026-12-29T02:49:50.623Z'
  content: '2026-12-29T15:16:44.408Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
ordinal: 44000
workflow_history:
  - at: '2026-12-28T21:55:31Z'
    status: To Do
  - at: '2026-12-29T02:49:50Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T03:04:19Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked by the maintainer after the first use on a reader: the X4 Pro has a touch screen, and the boot menu only takes the buttons. FR-004 asks for the buttons alone, so touch comes beside them and never in their place.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, a tap on a firmware starts it, and a tap elsewhere does nothing
- [x] #2 The menu works with the buttons alone as before, also if the touch chip does not answer
- [x] #3 The menu app fits its partition together with the code that puts a firmware back, checked in CI
- [ ] #4 On a reader, a tap starts a firmware, and the hosted firmware's own touch works afterwards
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. common/: a tap is a finger that comes down and is lifted on the same row, and was not there when the menu opened. A tap on a slot chooses and starts it, one elsewhere does nothing and does not stop the count. With tests on a computer. 2. common/: where the rows are, for the drawing and for the tap. 3. menu/main/touch.c: read the GT911 over I2C, after the first picture is shown, with the pins in the profile. If it does not answer, say so once and never ask again. Leave its pins as they were found before a firmware starts. 4. keys.py: a tap on each row, one elsewhere, a finger that slides off, and a build whose touch chip does not answer. 5. Look at the size.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Looked up on 2026-12-28, not tried:
- The chip is a GT911 at address 0x5D on I2C, SDA 39 and SCL 38, with GPIO 2 low for its power, by freeink-sdk's BoardConfig.h (MIT). The bus is shared with the clock and the battery gauge. eink-qemu has a GT911.
- Size, from a throwaway build: ESP-IDF's I2C driver and the reading of one touch add 16,464 bytes, 218,576 to 235,040. With the code of ISW-17 it is 252,320 of 253,952, so 1,632 bytes are left. I2C of our own over two pins should be much smaller. That was not measured.
- A tap that the hand makes while it holds the reader must not start something by accident.

In docs/proofs/menu-in-the-emulator.md, under 'A finger'. Criterion 3: 277,088 bytes, with the trial of the card 290,672, of 516,096, and CI checks both. A tap on a firmware is all that touch does. It does not read the Home key. When the row of ISW-17 comes beside it, a tap does nothing there: that stays with the buttons. A tap beside the rows does not stop the 30 seconds, as criterion 1 has it. The other way, that any finger stops them as a key does, is the maintainer's to choose. To try on a reader: a tap on each row, then the firmware's own touch, its clock and its battery; a hand that only holds the reader; the current while the menu app sleeps. To go back, the backup has to be restored: no command writes the menu app alone (ISW-57).

When ISW-17's question stands on the screen, a tap has to do nothing: the rows are not what the picture shows then. The one that is merged second brings a case for it in keys.py. The README keeps touch under 'What comes next' until criterion 4 is met. Sizes at the last build: 277,424 and 290,992 bytes. Before the yes to the try: this menu gives power to the touch chip, and resets it if it does not answer.

On the maintainer's reader, 2026-12-29: a tap on CrossInk starts it. Open: a tap on the other row, and the firmware's own touch after a tap.

On the maintainer's reader, 2026-12-29, with the build of 4bf3e47: the tap on the other row worked too, by their words. Open: the firmware's own touch after a tap.
<!-- SECTION:NOTES:END -->
