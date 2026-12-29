---
id: ISW-79
title: Leave the reader running after each command
status: To verify
assignee:
  - '@breferrari'
created_date: '2026-12-29T15:27:56Z'
updated_date: '2026-12-29T17:48:54Z'
field_updated_at:
  status: '2026-12-29T16:23:59.299Z'
  assignee: '2026-12-29T16:02:57.875Z'
  content: '2026-12-29T17:48:54.460Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 67000
workflow_history:
  - at: '2026-12-29T15:27:58Z'
    status: To Do
  - at: '2026-12-29T16:02:57Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T16:23:59Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On the maintainer's reader, 2026-12-29: after check, and update four seconds later, both without a write, the screen stood still for minutes with the cable in. The program had said that the reader was told to restart, and named the reset button. The owner took the cable off and pressed Power, and the boot menu opened. Not known: whether the reader was in download mode or off, and which of the two commands left it so. After other commands that day it came back by itself, as far as the owner said. A reset over USB is known to end in download mode if that was entered with the buttons (docs/proofs/p1-read-restore.md). Here it was entered over USB.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 It is known from a reader how often it stays, and in which state
- [ ] #2 The command ends with the reader running, or sees that it is not and says so
- [x] #3 What the text tells the owner to press is what worked on a reader
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Since ISW-78 each command says at its end: press the reset button and then Power, and if that does not help, take the cable off and press Power again. The first is known from docs/proofs/two-firmwares-on-a-reader.md, the second is what brought the reader back here. To try first: whether Power alone does it, with the cable on. If so, the reader was off with its last picture, and no command is at fault.

Plan: end each command with esptool's watchdog-reset instead of hard-reset, and name first what worked by hand. Found on the reader, in docs/proofs/two-firmwares-on-a-reader.md: it was neither off nor asleep, the stub was still running. Next on the reader: the first command of this build.

Open: why the loader saw a reset over USB (21) after the watchdog. It decides whether the menu or the chosen firmware comes after a command. If it arrives as the watchdog's own (16), the chosen firmware starts. That is not what the maintainer decided on 2026-12-28, where the menu opens after a reset by the installer, so it is open and theirs: is the chosen firmware fine there, or shall the loader open the menu then too? It was not seen on a reader. To look at on the reader: whether RTC_CNTL_STORE0 is empty after it, and the watchdog for download mode that was entered with the buttons; only then does ways-back.md say that the reader starts by itself. On the first try from Linux or Windows: read the port's line after the reset. Whoever adds a reader with another chip tries the watchdog there first: esptool switches it off for the ESP32-C6.

Criterion 1: three of three times that day, with esptool's stub still running. Criterion 3: cable off and Power, each time. To try for criterion 2, with nothing written: run check from this build with the cable in, and touch nothing. The boot menu, or the firmware used last, comes by itself.

Seen by others too: CrossPoint's installer for the browser says in its source that the X4 Pro and the X4 Classic can't be rebooted over serial, and does no reset there. The owner has to unplug the cable and hold Power. CrossInk's asks for the same. That supports the cause found here. It is also a reason to see the watchdog's restart on more than one unit before a release leans on it, since neither of them does that.
<!-- SECTION:NOTES:END -->
