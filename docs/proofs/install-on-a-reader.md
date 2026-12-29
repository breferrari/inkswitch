# inkswitch on a reader for the first time

Task ISW-20, on 2026-12-28. `inkswitch install` was run on one reader. The boot menu opened, and both firmwares started from it. One unit was used, so this says nothing yet about another one (principle VI).

The table that was written here was replaced on the same day by [one with more room for the menu](../../specs/001-boot-menu/plan.md#flash-layout-the-installer-writes-x4-pro-profile). A reader with it goes back with `restore` first.

## What it was run on

| | |
|---|---|
| Reader | Xteink X4 Pro, the unit of [P1](p1-read-restore.md) |
| Firmware | CrossPoint 2.1.0-dev+2ef913b in the first slot, the one in use, and 2.1.0-dev+5666388 in the second. The first has the SHA-256 `9845ca3d1d8923c2d9a31816153753c095676604fc49387c054524787041afb7`, read from the slot to the length of the image |
| inkswitch | Commit 3e24e4c: installer, loader and menu app |
| Tool | esptool 5.7.0 on macOS, over the reader's own USB |

## The run

1. `check`. Every start of esptool after the first found the reader in download mode.
2. `backup` into a new file, and `check --backup` on it. The chip's MD5 was that of the file. The command took 91 s.
3. `install` as far as its question, answered with no. The reader still equalled the backup. The plan was read.
4. `install` again, with the owner's yes for this run. All five steps were written, and the chip's MD5 fitted after each. The reader was told to restart.

The first firmware stayed where it was. The second moved from 0x7F0000 to 0x7D0000.

## What was seen afterwards

From the owner's words and a video of 63 s, looked at in steps of a fifth of a second.

| What | Seen |
|---|---|
| The boot menu | It opens, upright and readable, with both names, both versions and "last used" |
| Left, Right and Power | They move and choose |
| The firmware used before | It starts, and opens the book at a page in the middle, as a reader does that knows its settings and its card |
| Sleep, and a wake by Power | The firmware is back where it was. The boot menu does not open |
| Reset, with Power pressed too, while the firmware runs | The boot menu opens. The first picture came 2 to 3 s after the screen's light went out |
| The other firmware | It starts and shows its own version, 2.1.0-dev+5666388. Its home screen has the same book |
| From "Starting" to that firmware's first picture | About 4 s |

## Not known yet

- Whether a firmware showed on the screen between two commands of one run. The owner was asked to look, and nothing about it was written down.
- Whether Reset alone opens the menu. The owner pressed Reset and Power. [It does not](two-firmwares-on-a-reader.md), as was seen a day later.
- How long the same firmware takes to start without inkswitch. So it is not known what inkswitch adds to a start. The wake was seen and not timed, neither before the install nor after it: ISW-9.
- Sleep and wake of the second firmware, right after it was chosen.
- A firmware as it is released. Both were builds from CrossPoint's development.
- Twenty switches: ISW-16. The maintainer judges a start by use since 2026-12-29.
- `add`, `remove` and `inkswitch restore` on a reader, and an update by a firmware itself.
- What the panel said that it is. The log was not read.
