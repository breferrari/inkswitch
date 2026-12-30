# The steps of an install in an emulator

Task ISW-33, done on 2026-12-28. No reader was used, so nothing here is a claim about one (principle VI).

## What it was run with

eink-qemu 0.12.2, as in [P6](p6-emulator.md), and ESP-IDF v5.5.5. The list of writes comes from `installer/core`. ESP-IDF's own loader stands for the one that a reader is sold with. The two firmwares are small test apps.

## What was seen

[`install.py`](../../tests/emulator/install.py) starts the emulated reader 106 times, each time from the flash that a step of the install leaves. Each start came up with the firmware that the plan names, and the menu opened exactly when the new table was there.

- **Seven readers:** one firmware in the first slot or in the second, or two, with each one chosen, and with an otadata that is empty or names an empty slot.
- **Three flashes for each write:** its place erased, half of it written, and all of it. The loader and the table have only the last one: a cut inside them needs the backup. Since ISW-87 the script asks the core's lead what the reader does after a stop at each write, and starts a cut wherever it says that the reader starts. So does each of the scripts for an addition, an update and a removal.
- **The other order, table before loader,** starts the right firmware too, with ESP-IDF's own loader.
- **A wrong order is noticed:** with the second firmware moved before otadata names the first, 5 of 22 starts were wrong.

The tests of `installer/core` go through the same steps in memory, with a firmware of 3 MB that overlaps its own old place, and go on after a cut in each write.

## What it cannot show

- What the loader that a reader is sold with does at each step.
- A power cut on a real flash chip, which can leave a sector half erased.
- An install with released firmwares, or anything about their settings: that is ISW-26 and ISW-20.
