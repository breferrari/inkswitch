# A firmware is put back from the boot menu, in the emulator

Task ISW-17, on 2026-12-29. A firmware updates itself, and its update lands in the slot of the other one. The boot menu names what was overwritten, and writes it back from a file on the card, by three presses of the keys. No reader was used, so nothing here is a claim about one (principle VI).

The row is behind `ISW_PUT_BACK`, which is off in the menu app for a reader. CI builds both, and looks that the one for a reader has nothing in it that reads a card, writes a slot or offers the row.

![The screens: the row, the question, the firmware is back, no file, no firmware in the file, a damaged file, another firmware in the file](put-back.png)

## What was run

[`put_back.py`](../../tests/emulator/put_back.py) with eink-qemu 0.12.2, the loader and the menu app of this commit, and two test apps. The clock of the emulator ran no faster than a reader's.

| What | Runs | As expected |
|---|---|---|
| Put back by the keys into each slot, from FAT16, FAT32 and exFAT, and then a start of each firmware | 6 | 6 |
| Nothing written to a slot: no card, no file, a damaged or short file, one for another chip or for a later revision of the chip or its fuses, no firmware, another firmware, an update on trial, "no" as the answer, a panel that hangs at the question, a tap on the third row, taps at the question | 15 | 15 |
| The power cut at a write, and then the menu again, until the firmware is back | 228 | 228 |

These are 267 starts in 606 seconds, on 2026-12-29, with touch in the menu. A tap does nothing on the third row and under the question: writing over a slot is for the buttons alone.

The menu app has 294,688 of its 516,096 bytes with the row, and 277,920 without.

## Whether it is the same firmware

Task ISW-56, on 2026-12-29. The question also says whether the file is the firmware that was overwritten. The menu app compares the hash that it has just checked over the whole file with the one in the record.

![The question for the same file, for another version, for a file without a hash, and with the longest names and versions](put-back-same.png)

| The file | The menu says |
|---|---|
| The one that was overwritten | It is the one that was there |
| Another version of it, or another firmware | It is not the one that was there. It may be another version |
| One without a hash, or any file with a record from before the hash was kept | Whether it is the one that was there cannot be told |

`put_back.py` has these five cases. In each the question came, the answer was no, and no slot was written. With every fifth cut of the slot, and all of the record, 118 starts were as expected, 62 of them after a cut.

**An earlier inkswitch beside it.** The menu app of 9ec12a5, from before the hash was kept, was started by hand on such a flash. Once one of the record's two sectors had the hash, and once both had it, after two choices in the new menu app. Then a firmware was chosen in the earlier one, once and twice. At the end both names and the overwritten firmware were there, and the new menu app went on. Only the hash was gone, so it says that it cannot be told. The installer's code of 10d748a reads the test record with the hash as it reads the one without.

The first design was a version 2 of the record. With that in both sectors, the same two choices lost both names and the overwritten firmware for good, so it was dropped.

The last screen was made by hand, with names and versions of 32 letters. All lines are there. A version is cut at the edge after 25 letters, and in the two lower lines a name after 18 and a version after 14.

"The one that was there" is about the bytes. It does not say who made them.

## What went wrong on the way

- **On the emulator's fast clock, 1 of 6 runs lost a press.** There the 30 seconds of the menu are about one second on the computer, and a script that is late presses a key in the firmware that has started already. Pressed 1.0 to 2.5 seconds late on purpose, it failed each time. On the slower clock it did not. `keys.py` and `back.py` still use the fast one.
- **On a busy computer, 2 of 220 cuts ran out of time.** One of them was still writing. With more time, and nothing else running, none did.
- **A question that the panel could not draw took Power for a yes.** Now it is not asked. With that rule taken out, the case fails.

- **A file could pass and be refused by the loader, with the old firmware gone.** The menu compared the chip's revision and not that of its fuses, which ESP-IDF's loader looks at too. Found in the review. Now it compares both.

## What this does not show

- Any time or battery on a reader, a real card, and a real update of a released firmware. The task has that try.
- Where a file came from. The menu checks that it is whole and shows its version. It is as trustworthy as what can write to the card. In the last screen the file calls itself something else than the firmware that is missing. The menu says so, unless that is the name of a library, and after a yes the slot gets the name of the missing one.
- How long the owner waits. The file is read whole three times: for the question, again before the erase, and to be written.
