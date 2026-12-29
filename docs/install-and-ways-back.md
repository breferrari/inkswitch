# What an install changes, and every way back

Before anything is written, inkswitch copies the whole flash of your reader into a file on your computer and compares it with the chip. That file is every way back in one, and without it there may be none. **Keep it, keep it in two places, and [keep it private](backups.md).**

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

**Which backup?** `install`, `add`, `update` and `remove` each want or make one, so you may have several. The one from before the install is your reader as it was before inkswitch. The newest is your reader before the last change.

| You want | Do this | You need | What is lost |
|---|---|---|---|
| **The reader exactly as it was when a backup was made** | `inkswitch restore <backup>` | That backup | What came into the flash since then: a firmware you added or updated, and new settings and networks there. The card stays as it is now |
| **The same, with esptool alone** | The command below | That backup and [esptool](https://github.com/espressif/esptool) | The same |
| **inkswitch gone, and today's firmware kept** (not tried on a reader yet) | `inkswitch remove --keep <1 or 2> --backup <new file> --originals <file>.originals` | The originals, or the full backup from before the install | The firmware that you don't keep: it is only in the new backup that `remove` makes first. Afterwards there is one firmware, in the first slot, and the second is empty |
| **The inkswitch from before an `update`** (not tried on a reader yet) | `inkswitch update --build <folder of that build> --backup <new file>` | The two files of that build | Nothing else: your firmwares and settings stay |
| **A firmware back that an update overwrote** | `inkswitch add <its file> --backup <new file>` | The file of that firmware, as its project releases it | Whatever is in that slot now. It is in the new backup |

With esptool alone:

```sh
esptool --port <port> write-flash --flash-mode keep --flash-freq keep --flash-size keep 0 <backup>
```

`0` is the beginning of the flash, and the backup is the whole of it. Use only a backup of the same reader: it holds what belongs to that one alone. `inkswitch restore` refuses one of another reader, unless you ask for that with `--other-reader`. Then it makes a backup of the reader that is connected first. If such a restore was cut off and you brought the reader back with esptool alone, give `--backup` a new name the next time. With the old one it is taken for the restore that was cut off, and what came to the reader since is in no backup.

**Without any backup and without the originals, inkswitch cannot make the reader as it was.** What is left then is an installer of a firmware's own project that writes the loader and the table too. Nobody has tried one over inkswitch.

## When the reader no longer starts

If one of the firmwares crashes and the menu still opens, choose the other one there. Nothing has to be written for that.

Otherwise the way in is a part of the chip that no write to the flash can change. By their owners' reports some readers are sold with it closed, and `install` refuses those.

1. Connect the USB cable, and run `inkswitch check`. It only reads. If it finds the reader, go on with step 3.
2. If it does not, use the buttons: hold Left, press and release Reset, and hold Left for a few seconds more. The screen shows nothing new. Run `inkswitch check` again. If the reader started as usual or is not found, try once more and hold Left for longer: when this was tried, on a reader that still started, it took two tries.
3. Run `inkswitch restore <backup>`, or the esptool command.
4. Press Reset, and then Power. With a backup from before the install, your firmware starts as it did then. With a later one, the boot menu opens.

## When a command was cut off

Run the same command again, with the same file names. `install`, `add`, `update` and `remove` go on where they stopped, and `restore` writes all of it once more. Until then the reader may not start, and that is no damage. Each command prints what to do when it stops.

Which of these ways was tried, and on what, is in [the proof](proofs/ways-back.md).
