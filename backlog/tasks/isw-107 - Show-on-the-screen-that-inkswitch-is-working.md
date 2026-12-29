---
id: ISW-107
title: Show on the screen that inkswitch is working
status: To Do
assignee: []
created_date: '2026-12-29T22:40:06Z'
updated_date: '2026-12-29T22:44:48Z'
field_updated_at:
  content: '2026-12-29T22:44:48.466Z'
labels: []
dependencies: []
references:
  - specs/001-boot-menu/spec.md
ordinal: 93000
workflow_history:
  - at: '2026-12-29T22:40:08Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
While inkswitch reads or writes the flash from a computer, the screen keeps whatever was on it, often the boot menu, and the buttons do nothing. That looks frozen. Wanted: whenever inkswitch works on a reader, its screen says so by itself, in place of the menu. The owner chooses nothing for it. The helper that runs in the chip then cannot draw, but the panel keeps a picture without power, so it has to be drawn before the work and again at the end. Two ways to look at: the computer tells the menu app over USB, which draws and then lets the chip go into download mode. Or the computer loads a small program into the chip's memory that only draws. The second also works when a firmware runs, or when the reader is in download mode already.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Which way works is known, with a source and a run in the emulator, for a reader that shows the menu, one that runs a firmware, and one that is in download mode already
- [ ] #2 The picture says that inkswitch is working, that the cable stays in and that no button is pressed
- [ ] #3 At the end, and after a stop, the screen no longer says that it is working, or the owner is told what to press
- [ ] #4 Nothing is written to the flash for the picture (principle III)
- [ ] #5 The spec says it, after the maintainer's yes
- [ ] #6 The picture carries the way out for a stop that nobody sees, such as a pulled cable: if it stays for more than a few minutes, take the cable off and press Power
- [ ] #7 If a program is loaded into the chip's memory to draw, that is only after the model is settled, because the pins differ, and the program is built from the repository and fixed by its hash
- [ ] #8 Each run on a reader has its owner's yes, also one that only draws
<!-- AC:END -->
