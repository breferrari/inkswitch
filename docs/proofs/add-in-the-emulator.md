# Add a firmware beside another one, in the emulator

2026-12-28, eink-qemu 0.12.2. No reader was connected to anything here.

[`add.py`](../../tests/emulator/add.py) makes a flash with inkswitch by the core's own install, and goes through the core's list of an addition. It starts the emulated reader from the flash after each write, and after cuts inside each write: at its beginning and at each quarter, or after 16 bytes for an entry of otadata. At the end it lets otadata name the new firmware, as the boot menu does for a choice.

| Case | Starts as expected |
|---|---|
| Into the empty slot | 12 of 12 |
| Over the second, the first is chosen | 12 of 12 |
| Over the first, the second is chosen | 12 of 12 |
| Over the first, which was chosen | 21 of 21 |
| Over the second, which was chosen | 21 of 21 |

The boot menu opened each time, with a version for each firmware. In all states but the last of each case the firmware that stays came up, and in the last the new one.

## Two released firmwares

By hand, with the files as their projects release them: CrossPoint 2.1.0 for the X4 Pro (SHA-256 `e815cb53`...) on a reader with inkswitch, and HA Paper 0.3.1 (`ed1b4961`...) added beside it. The boot menu listed both by name and version. Started from there, HA Paper came up at its first setup screen. CrossPoint started too, but this run had no card, so it only showed "SD card error". [With a card](released-firmware-in-the-emulator.md) it was tried afterwards, without `add`. Neither slot was changed. The files are not in this repository.

## Not shown

- **What two firmwares do to each other's settings.** Both keep them in the same `nvs` and on the same card. [Two firmwares on one card](two-firmwares-one-card.md) has it for two of them.
- **A sector that is half erased,** as a real flash chip can leave it.
- **A reader.**
