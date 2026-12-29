# Quickstart: is the web installer right?

What proves the feature. The tools are those of [the first feature](../001-boot-menu/quickstart.md), and a Linux with Chromium and Firefox for the emulated chip as a USB port, as in [proof P7](../../docs/proofs/p7-browser-read.md).

| # | Do | Expect | Shows |
|---|---|---|---|
| 1 | `cargo test --workspace` in `installer/` | All cases of the list for both slots, with a whole firmware after each write | FR-001, FR-002, FR-011 |
| 2 | The page's tests under Node | The guard refuses what is not announced. No name of a model or a firmware in the logic | FR-003, FR-006 |
| 3 | In both browsers: connect an emulated reader and save. In Chromium into a picked folder, once with the window closed, once with a backup of the same name there, and once with a read that does not equal the chip's checksum. In Firefox as two downloads that are given back | The table is right, the file equals the flash, and its description lies beside it. The older backup is unchanged. After the wrong read no file was made | Story 1, SC-003 |
| 4 | Install with the command line, damage the loader, restore on the page | The flash equals the backup | Story 2 |
| 5 | Each with the first and with the second slot running before: one new beside the old one; two new on the stock firmware; replace one slot; change a name | Both firmwares start from the menu. What was kept is the same | Story 3 |
| 6 | 5 with a cut at each write, connected again with the page opened anew | It goes on, or puts the backup back | FR-012, SC-002 |
| 7 | The page and `inkswitch setup`, same reader, files and names | The same flash | SC-003 |
| 8 | An older inkswitch, update | Only the loader and the menu app differ | Story 4 |
| 9 | The table of another reader with the same chip and flash, picked as an X4 Pro. The BOOX Picco's first | It stops at connect, says it is another reader, and writes nothing | FR-004 |
| 10 | Keyboard alone, then a screen reader | Every step can be done and is told | FR-026 |
| 11 | On a reader, as below | As in the emulator | Principles II and VI |

## On a reader

Each with its owner's own yes, in this order. A fresh backup that was checked comes before the first write.

1. Read the whole flash in the browser, and compare it with the command line's.
2. Nothing is written: bring the healthy reader into the download mode with its buttons, and let the page reach it there. If that fails, 4 is not tried.
3. Restore the backup of today on the page, on the healthy reader.
4. A cut in the loader, and the restore on the page. **What the owner says yes to:** the reader does not start until a restore worked. The command line's restore with the same backup, and the buttons, are the way back that was seen on this reader. The page's restore is what is being tried, not what is relied on.
5. Set-up: one new firmware, then two.
