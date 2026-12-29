# P4: a firmware from the card back into its slot, in an emulator

Task ISW-47, done on 2026-12-28. The menu app read a firmware from an emulated card and wrote it into a slot, with a cut at each step. No reader was used, so nothing here is a claim about one (principle VI). The try on a reader is ISW-10.

Only a build for tests has this code. The menu app for a reader does not: CI looks for it there.

## What it was run with

eink-qemu 0.12.2, as in [P6](p6-emulator.md), and ESP-IDF v5.5.5 with its FatFs R0.15. The cards are made by [`card.py`](../../tests/emulator/card.py), 64 MB each. The disk checks of macOS found no fault in them, with FAT16, FAT32 and exFAT, each once with files in one piece and once with files whose clusters lie in another order.

## The size

The menu app may have 253,952 bytes.

| Menu app | Bytes |
|---|---|
| As it is for a reader, before and after this task | 218,368 |
| With ESP-IDF's own FatFs, FAT only, before the check of the file was written | 280,160 |
| With the same FatFs and settings of our own, read only, FAT only, before the check | 252,704 |
| The same with exFAT | 254,368 |
| The same without the texts of failed asserts | 231,264 |
| **As built: the last one, with the check, the order of the writes and the trial** | **233,760** |

So it fits only without those texts (`CONFIG_COMPILER_OPTIMIZATION_ASSERTIONS_SILENT`). A failed assert still stops the program, and does not say which one it was. The setting is in the build for tests alone. What that means for a reader's menu app is for ISW-17.

## The order

1. The file is checked whole: the chip, the checksum, the hash if there is one, the size against the slot, and nothing behind the image but 0xFF.
2. The blocks that the image needs are erased, 64 KB at a time.
3. All but the first 4 KB are written, read back, and compared with what was checked.
4. The first 4 KB are written and read back. The image's header is in them. If they are not right, they are erased again.

otadata and the record are not written.

## What was seen

[`back.py`](../../tests/emulator/back.py) made 862 starts in about four minutes, all as expected:

- **Written and started:** 12 of 12. Both slots, each with otadata naming it and naming the other one, on each kind of card. The slot equals the file, and nothing else in the flash changed, not even behind the last erased block. The card is the same byte for byte.
- **Refused, and nothing written:** 11 of 11. One wrong bit, cut short, no firmware, for another chip, longer than the slot, something behind the image, no such file, no such folder, no file system, a damaged one, no card.
- **The cases of [`whole.txt`](../../common/testdata/whole.txt):** 10 of 10. Written if the loader starts them, and refused if not.
- **Another byte after the check:** the menu app says that the slot is not the same, and leaves it without a header.
- **A cut at each of the 51 erases and writes, in its middle and after it:** 404 of 404, for each slot with otadata naming it and the other one. The steps are those that the menu app logged, done one by one to the flash as it was. All of them together give the flash that the emulator had.
- **A real one, once by hand:** CrossPoint 2.1.0 for the X4 Pro as released (SHA-256 `e815cb53`...), from a card with FAT32 and from one with exFAT. The slot equalled the file, and CrossPoint came up at its home screen.

What the owner finds after a cut:

| otadata names | The cut was | A start by hand | A wake |
|---|---|---|---|
| the other slot | anywhere | The menu, and then the other firmware | The other firmware |
| this slot | before the last write | The menu. It says that nothing is chosen, and waits | The menu again |
| this slot | in the last write | The menu. It lists the firmware, and says that it does not start after it tried | The menu again |

After each cut the same order was given again, and the flash was then the same as without a cut.

## The rules on a computer

[`test_back.c`](../../common/test/test_back.c) runs the check and the order against a slot in memory: a cut in each step, each step that fails, and a wrong bit in the middle and at the end of each write. Eleven faults were planted in the code, one at a time, and the tests caught each. Two of them, the header first and no check of the file, were built into the menu app too, and `back.py` caught both.

## What it cannot show

- How long it takes on a reader, what it does to the battery, and a real cut: ISW-10.
- Whether our code finds a real card. The lines, the power and the four tries are as in freeink-sdk, and the emulator is more patient than a card.
- How the card that is sold with a reader is formatted.
- A card with a GUID partition table, as a Mac can make one. The test cards have an MBR. By their sources, neither FatFs with our settings nor SdFat 2.3.1, the card library in CrossPoint 2.1.0, reads such a card.
- A flash that is half erased. Here the half of a block is clean. In a real one the bits may be in between.
- An image that the loader refuses for the chip's revision or for a segment's address. The check does not look at them, and the installer does not either.
- A card that is taken out in the middle. That reading fails is tested on a computer only.
- What the names, the record and otadata should say afterwards. The record here knew the firmware already.
