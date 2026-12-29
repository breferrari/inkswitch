---
id: ISW-49
title: Let the owner tap a firmware in the boot menu
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T21:55:26Z'
updated_date: '2026-12-29T02:50:56Z'
field_updated_at:
  status: '2026-12-29T02:49:50.623Z'
  assignee: '2026-12-29T02:49:50.623Z'
  content: '2026-12-29T02:50:56.395Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked by the maintainer after the first use on a reader: the X4 Pro has a touch screen, and the boot menu only takes the buttons. FR-004 asks for the buttons alone, so touch comes beside them and never in their place.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, a tap on a firmware starts it, and a tap elsewhere does nothing
- [ ] #2 The menu works with the buttons alone as before, also if the touch chip does not answer
- [ ] #3 The menu app fits its partition together with the code that puts a firmware back, checked in CI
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
<!-- SECTION:NOTES:END -->
