# Every way back, and where it was tried

Task ISW-58, put together on 2026-12-29 from the runs that are linked here. Nothing new was run for it. On a reader means one Xteink X4 Pro, so it says nothing yet about another one (principle VI).

| Way back | On a reader | In the emulator |
|---|---|---|
| `inkswitch restore`, over inkswitch | Yes, and the chip's MD5 was that of the backup: [two firmwares on a reader](two-firmwares-on-a-reader.md) | Yes, also with the loader and the table damaged: [with the real esptool](install-through-esptool.md) |
| esptool alone | Yes, with the same three `keep` options, and a second read was equal: [P1](p1-read-restore.md) | `restore` starts the same command there |
| `inkswitch remove` | No. That is ISW-21 | Yes, with each firmware kept, and an update by itself afterwards: [the steps](remove-in-the-emulator.md), [with the real esptool](install-through-esptool.md) |
| `inkswitch update`, with the build from before | No. The same two writes by hand, with esptool: [two firmwares on a reader](two-firmwares-on-a-reader.md) | Yes: [the steps](update-in-the-emulator.md) |
| `inkswitch add` over an overwritten firmware | `add` over another firmware, yes: [two firmwares on a reader](two-firmwares-on-a-reader.md). After an update, no | Yes, over another firmware: [the steps](add-in-the-emulator.md) |
| Download mode with the buttons | Yes, with a flash that was whole. It took two tries, and Left had to be held for longer: [P1](p1-read-restore.md) | It has no such buttons |
| A command that was cut off, run again | No | Yes, for all five: [with the real esptool](install-through-esptool.md) |
| The other firmware from the menu after three crashes | No | Yes: [the menu](menu-in-the-emulator.md) |

Since 2026-12-30 the rules that lead through the writes are shared with the page (ISW-87). The calls to esptool stayed the same, held by a record from before. No run on a reader is newer than that, so the next write on one is the first after the move.

Since ISW-93 the lists of `install` and `add` are made by the code that also makes the list for both slots. Their bytes stayed the same, held by the lists written down before and by the emulator's scripts. That is a second move since the last write on a reader, so the next one is the first after both. Of the list for both slots, damaged slots, an update that was undone and the same file twice were tried in memory only, and not in the emulator.

So these were never seen on a reader: a flash that really does not start, a write that was really cut off, `remove`, and `update` with an older build.
