# The boot menu in an emulator

Task ISW-16, done on 2026-12-28. No reader was used, so nothing here is a claim about one (principle VI).

## What it was run with

eink-qemu 0.12.2, as in [P6](p6-emulator.md), and ESP-IDF v5.5.5. The menu app is 233,440 bytes of its 253,952.

## What was seen

[`keys.py`](../../tests/emulator/keys.py) has 14 cases, all as expected. Each reads otadata and the record back from the flash, and compares every other partition with what it was before.

- **A choice** in both directions starts the other firmware, and it starts again after its own restart and after a sleep. Only otadata and the record are written. To start the one used last writes nothing.
- **A damaged image** is refused before anything is written, and the menu says so. Then the one used last starts.
- **A new image in a slot** gets the name of the firmware that ran before, with its own version, or no version. Never the old one.
- **With nothing to start,** the menu app sleeps after 5 minutes. Power wakes the reader into the menu.
- **The picture** is the same on UC8279, UC8179 and SSD1677. The emulator has the SSD1677 only on its X4 Classic, which has the same chip and other pins.

## Two released firmwares

| Firmware | Slot | SHA-256 of the file, first 8 digits | What came up |
|---|---|---|---|
| CrossPoint 2.1.0 | app0 | `e815cb53` | Its home screen |
| HA Paper 0.3.1 | app1 | `ed1b4961` | Its first setup screen |

Both were started from the menu, and neither slot was changed. The version of CrossPoint was found by the rule in `profiles/firmwares.txt`. Left alone at that screen for 50 seconds, more on the emulated clock, neither restarted itself.

## What it cannot show

- Pins that a firmware holds for its sleep. The menu app releases them first, as freeink-sdk does.
- How soon a real panel says that a refresh has begun. The menu app waits for that up to 100 ms.
- How any of this looks on a real panel, and how long it takes there.
- Which level the keys have on a reader, and whether Power wakes it from the menu app's sleep.
- What a real panel answers. An SSD1677 is concluded from silence, and a broken line, a wrong pin or a panel that is not there is silent too. Then the menu app sends the whole drawing sequence of an SSD1677 to whatever is there. So at the first try on a reader, read the line `menu: panel` in the log before believing the picture.
- An update by one of the two firmwares, or its sleep: that is ISW-26.
