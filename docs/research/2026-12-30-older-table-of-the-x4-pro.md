# What the older table of the X4 Pro changes

On 2026-12-30. A note of facts, for ISW-100. Whether `install` takes this table is not decided here. Nobody here has a reader with it: what is said of such readers is read, and what was tried was tried in the emulator.

| Short | What |
|---|---|
| `F` | [Free-Ink's SDK, commit 96fae03, its page on the X4 Pro](https://github.com/Free-Ink/freeink-sdk/blob/96fae03e97cc4cab26de6927b12d3d61acacb62c/docs/xteink-x4pro-support.md), "Partitions" |
| `T` | [CrossPoint's tools, commit a329bca](https://github.com/crosspoint-reader/crosspoint-tools/tree/a329bca0ec20a8fa352ffd8090397b5314f6622d): `unlocker-tool/README.md` and `src/lib/flasher.js` |
| `C` | [CrossPoint 2.1.0, commit 67cd59b](https://github.com/crosspoint-reader/crosspoint-reader/tree/67cd59b8ee37008f0d766fd36ee4be4cebf0fb50) |
| `E` | The emulator project x4pro-emu, commit 7df1a46, from the dumps of one reader: [the table](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/docs/device/partitions.md) and [the stock firmware Licorice](https://github.com/kycube/x4pro-emu/blob/7df1a46360e16ab9b1165f883572020dbf84b7c9/docs/stock-licorice.md) |
| `P` | The maker's full package for the X4 Pro, version 26102901, SHA-256 `25510670…bf66d0` |

## In short

- **One partition has another name and another type. Nothing is moved.** Offsets and sizes are the same in all sources.
- The stock firmware 26102901 takes either name. In the emulator it kept its data when the table under it changed from the older one to inkswitch's.
- Stock versions before Licorice are reported to keep nothing there but one `README.md` (`E`).
- `install` refuses the older table because it compares the names too.
- Not known: how many readers have it. And no older stock version was tried under inkswitch's table with something of its own in that partition.

## The two tables

| Partition | Offset | Size | Older (`F`, `T`, `E`) | Newer (`P`, and one reader) | inkswitch's |
|---|---|---|---|---|---|
| `nvs` | 0x9000 | 0x5000 | same | same | same |
| `otadata` | 0xE000 | 0x2000 | same | same | same |
| `app0` | 0x10000 | 0x7E0000 | same | same | shorter |
| `app1` | 0x7F0000 | 0x7E0000 | same | same | moved and shorter |
| the small one | 0xFD0000 | 0x14000 | `spiffs`, type `spiffs` (0x82) | `littlefs`, type `littlefs` (0x83) | `littlefs`, type `spiffs` (0x82) |
| `coredump` | 0xFE4000 | 0x1C000 | same | same | same |

- `F` has the older table from a dump of a reader. `T` names it "Factory X4 Pro layout, verified against a 16 MB full-flash dump". `E` has it from a dump too. All three may come from the same reader.
- An update of the firmware writes a slot and `otadata`, and not the table. So a reader that was sold with the older table keeps it. `E` saw that: after the update from 7.6.8 to Licorice the table was unchanged, and Licorice made its own file system in the partition called `spiffs`.
- inkswitch's table gives the small partition the type 0x82, also on a reader that had 0x83. Nobody decided that: the [plan](../../specs/001-boot-menu/plan.md) says "as shipped". ISW-111 asks about it.

## Who looks for the small partition, and how

| Firmware | Looks for | Older table | inkswitch's table |
|---|---|---|---|
| Stock, 26102901 | the name `littlefs`, and `spiffs` if there is none (the two names lie side by side in the app, and the runs below fit) | found | found |
| CrossPoint 2.1.0 | nothing on an X4 Pro. Its cache for fonts looks for the type 0x82 (`C`, `lib/EpdFont/FlashBlobCache.cpp`), and it is left out of a build for a reader with PSRAM, as the X4 Pro is | not looked for | not looked for |
| CrossInk 2.1.0 | the name `spiffs`: [see the proof](../proofs/two-firmwares-one-card.md) | found, and at 80 KB too small for what it keeps there | not found, as on every reader with inkswitch today |

In both cases CrossInk keeps its languages and hyphenation in a file on the card, `/.crosspoint/asset-cache.bin`. It makes that file when the owner first installs such a pack ([AssetCacheStorage.cpp](https://github.com/uxjulia/CrossInk/blob/1a79aeb7d328e44574613245a56668b8608ec906/lib/AssetCacheStorage/AssetCacheStorage.cpp)). Read in the source, and not tried.

## The stock firmware with each name, in the emulator

eink-qemu 0.12.2, machine `x4pro`, the app of `P`, empty settings, a card with one book. The loader and the menu app of commit 0e1a105. One run each.

| Flash | What it did with the small partition |
|---|---|
| as shipped, newer table | made a file system there, 5 sectors |
| as shipped, older table | the same, byte for byte |
| as shipped, a third name as a control | nothing |
| older table, started again | read it, and changed nothing |
| **the data from the older table, under inkswitch's table** | **changed nothing: the data is as it was** |
| the data from the newer table, under inkswitch's table | the same |
| something foreign there, newer table | wrote a new file system over it |
| something foreign there, older table | the same |

The first screen was drawn with the older table and under inkswitch's.

## What it would take

- `installer/core/src/check.rs` decides in one place, `layout`, whether a table is the one as shipped. `remove` asks the same function about the originals. The profile holds one table, and would have to hold a second name.
- The list of writes does not change: the slots lie in the same places, and the small partition is never written.
- `restore` and `remove` bring back the reader's own table from the backup, with its own name.

## Not verified

- How many readers have the older table.
- What a stock version before Licorice does with its own `README.md` there when the name changes. `E` names nothing else in it. Licorice writes a new file system over what is foreign with either name, as the runs show.
- Whether such a version finds the partition by the name `littlefs`. 7.6.8 [drew its first screen as shipped with both names](../../specs/002-web-installer/research.md#the-stock-firmware-under-inkswitch-in-the-emulator), and a [set-up of both slots](../../backlog/tasks/isw-93%20-%20Set-up-both-slots-with-one-list-of-writes.md) refuses to keep that version.
- The loader of such a reader. `install` compares its flash settings with ours, and refuses if they differ.
- Anything on a reader.
