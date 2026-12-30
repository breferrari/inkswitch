# Let the stock firmware update itself and install a font under inkswitch, in the emulator

2026-12-30, eink-qemu 0.12.2, machine `x4pro`, no network. Task ISW-106. No reader was connected to anything here.

**XT Licorice 26102901** (the app in the maker's package, SHA-256 `ea26cc60...`) in one slot and **CrossPoint 2.1.0** (`e815cb53...`) in the other, under the loader and the menu app of commit e56e7ab. The state is a made one and no reader's: `nvs` is empty, and the card holds only the file that is named. Touch and keys were given as an owner gives them. After each step the flash was compared with what it was before. No image and no font of anybody is in this repository.

## In short

**Both write the other slot, from its first byte, and what was there is gone.** Neither says so on its screen.

| Done in Licorice | Slot 2 runs Licorice | Slot 1 runs Licorice |
|---|---|---|
| Update from a file on the card | CrossPoint in slot 1 is replaced by the file | CrossPoint in slot 2 is replaced by the file |
| Install a system font | The font lies over the start of CrossPoint in slot 1 | The font lies over the start of CrossPoint in slot 2 |

The loader, the partition table, the menu app, and the slot that Licorice runs from stayed as they were.

## The update from the card

Hold Power and both side keys for 5 seconds while Licorice starts. "Flash from SD card" opens, with a `.xota` or `.bin` file from the card's root folder. The file here was Licorice's own app as a `.bin`.

- "Flash now" wrote the file into the other slot, byte for byte, and then `otadata`, which names that slot. The screen says that a `.bin` is not checked for model or version. It does not say that something is overwritten.
- The new one starts by itself. **It is on trial** until it reached its home screen: some seconds after that `otadata` had it as valid.
- Reset before that: the menu names Licorice in both slots, marks the old one, and says "An update did not say it works. Licorice starts instead."

## The system font

Settings, Display, System font, Install from storage. Licorice takes only files of its own format, XTSF, from the folders `fonts`, `font` and `Pushed Fonts`. A pack of 2 MB was made for this try, with the header that Licorice checks and with nothing to draw. It starts with the letters `XTSF`. An image of a firmware starts with the byte 0xE9. So the slot no longer looks like a firmware.

- "Install" starts at once, without a question. The pack was then in the other slot, byte for byte, from its first byte. Behind it the rest of CrossPoint was still there, which is of no use.
- After a reset the menu shows that slot as **Empty**. `inkswitch add` takes such a slot as it takes an empty one: [a test](../../installer/core/tests/add.rs) goes through its writes, with a cut after each.
- Licorice keeps a copy on the card, at `XTData/sysfont/installed.xtsf`.
- CrossPoint was put back into its slot, and Licorice started once more, with the font marked as in use and the copy on the card. In 21 seconds it wrote nothing there. It came up at its home screen, with readable text. That was one start, without a sleep and without a book.

Read in its code, and not seen: it takes the slot from ESP-IDF's function for the next update, for the font as for the update. So on a reader as it is sold, the font lies where the last version was. Before an update it notes that the font has to come back, and writes the font again after it. A pack may be as large as a shipped slot, and one that is larger than the other slot is refused.

## What it cannot show

- **The update over Wi-Fi.** It needs the maker's server. The code asks for the same slot, by the same function.
- **A `.xota` file.** None was at hand.
- **A font from the maker.** Licorice crashed once after each install of the made pack, and started again. The pack has nothing to draw, which is the likely cause. A real one was not tried.
- **Whether the font comes back after an update,** and what that does to a firmware that was put into the slot in the meantime.
- **A reader.**
- **Another version** of the stock firmware.
