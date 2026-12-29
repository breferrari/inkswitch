# What an install changes, and every way back

Before anything is written, inkswitch copies the whole flash of your reader into a file on your computer and compares it with the chip. That file is every way back in one. **Keep it, keep it in two places, and [keep it private](backups.md).**

This page is for the Xteink X4 Pro.

## What an install changes

| | |
|---|---|
| **Replaced** | The loader, a small program that starts the reader (the first 32 KB of the flash), and the partition table, which says what is where. The two originals are saved again in a small file beside the backup, with `.originals` at the end of its name |
| **Added** | The menu app, and a record of 8 KB with the names of your firmwares. They take the end of the second slot, which no firmware that we know of needs |
| **Moves** | A firmware in the second slot goes 256 KB further to the front, byte for byte. If it is the only one, it goes into the first slot |
| **Stays** | The firmware in the first slot, the settings and networks in the flash, and the card |

Each slot is 7,995,392 bytes afterwards. As sold, it is 256 KB more.

Nothing is burned into the chip, so nothing here is for good.

## Every way back

| You want | Do this | You need | What is lost |
|---|---|---|---|
| **The reader exactly as it was** | `inkswitch restore <backup>` | The backup | What came into the flash since the backup: a firmware you added or updated, and new settings and networks there. The card stays as it is now |
| **The same, without inkswitch** | The command below | The backup and [esptool](https://github.com/espressif/esptool) | The same |
| **inkswitch gone, and today's firmware kept** | `inkswitch remove --keep <1 or 2> --backup <new file> --originals <file>.originals` | The originals, or the full backup from before the install | The firmware that you don't keep. It is in the new backup that `remove` makes first |
| **A firmware back that an update overwrote** | `inkswitch add <its file> --backup <new file>` | The file of that firmware, as its project releases it | Whatever is in that slot now. It is in the new backup |

Without inkswitch:

```sh
esptool --port <port> write-flash --flash-mode keep --flash-freq keep --flash-size keep 0 <backup>
```

`0` is the beginning of the flash, and the backup is the whole of it. Use only a backup of the same reader: it holds what belongs to that one alone.

## When the reader no longer starts

The way in is part of the chip and cannot be overwritten:

1. Connect the USB cable.
2. Hold Left, press and release Reset, and hold Left for a few seconds more. The screen shows nothing new. If the reader starts as usual, try again and hold Left for longer.
3. Run `inkswitch restore <backup>`, or the esptool command.
4. Press Reset, and then Power.

If one of the firmwares crashes and the menu still opens, choose the other one there. Nothing has to be written for that.

## When a command was cut off

Run the same command again, with the same file names. `install`, `add` and `remove` go on where they stopped, and `restore` writes all of it once more. Until then the reader may not start, and that is no damage. Each command prints what to do when it stops.

Which of these ways was tried, and on what, is in [the proof](proofs/ways-back.md).
