---
id: ISW-47
title: Write an image back from the card in the emulator
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T20:07:25Z'
updated_date: '2026-12-28T20:43:22Z'
field_updated_at:
  status: '2026-12-28T20:43:22.803Z'
  assignee: '2026-12-28T20:07:30.517Z'
  content: '2026-12-28T20:43:22.803Z'
labels:
  - phase-1
  - US3
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
ordinal: 43000
workflow_history:
  - at: '2026-12-28T20:07:27Z'
    status: To Do
  - at: '2026-12-28T20:07:30Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T20:43:22Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4, 5, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The part of ISW-10 that needs no reader. The menu app's code reads a released image from /inkswitch/ on the card and writes it into a slot. ISW-10 stays for the reader: time, battery, a real cut. What the menu says, when it offers this, how the image is named afterwards and how a copy gets onto the card stay with ISW-17. Until that is built, a released menu app must not be able to write a slot.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, from a card with FAT32 and from one with exFAT, the slot equals the file afterwards and the firmware starts
- [x] #2 After a cut at each write, the menu opens, the slot is known as not whole or is whole, and a second run finishes
- [x] #3 A file that is not a whole firmware for this chip, or does not fit, is refused before the slot is erased, by the rule that the installer goes by, tested against the same data
- [x] #4 The other slot, nvs, otadata, the record and the card are the same byte for byte after each run, cut or not
- [x] #5 The menu app as it is released has none of this code, and is the same size as before
- [x] #6 The size with this code is written down, with the settings it needs
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The size, measured on 2026-12-28 with throwaway builds, before any of this. The partition has 253,952 bytes, and the menu app 218,368. With code that mounts a card, reads a file and writes a slot, but without the check of the file:
- ESP-IDF's own FatFs, FAT only: 280,160. It does not fit.
- The same FatFs R0.15 with settings of our own, read only: 252,704 with FAT, 254,368 with exFAT too.
- The last one without the texts of failed asserts (CONFIG_COMPILER_OPTIMIZATION_ASSERTIONS_SILENT): 231,264. A failed assert still stops the program, and says no longer where. So it fits with 22 KB to spare, and the table stays as it is.

1. File systems: FAT16, FAT32 and exFAT. CrossPoint 2.1.0 reads them all (SdFat 2.3.1, SDFAT_FILE_TYPE 3), and cards above 32 GB are sold with exFAT. ESP-IDF v5.5.5 fixes exFAT and read-only to off in its ffconf.h. So CMake copies ff.c, ff.h, ffunicode.c and diskio.h from the ESP-IDF that builds, beside a ffconf.h of ours. No code of FatFs comes into this repository.
2. The card cannot be written, by construction: FF_FS_READONLY leaves the writing code out, our disk layer has no write, and the test looks that sdmmc_write_sectors is not in the program. Each run compares the card's image too.
3. The wiring is what freeink-sdk f588436 has, the one in CrossPoint 2.1.0: SDMMC, one data line, CLK 41, CMD 42, D0 40, and GPIO 5 on when low, switched off for 80 ms and on for 120 ms before each of four tries. It goes into profiles/xteink-x4-pro/pins.h. On a reader it is not known to work from our code.
4. The check of the file, in common/src/isw_whole.c: chip, segments, checksum, hash, and the size against the slot, as the installer's Image::starts does. Tested on a computer with common/testdata/whole.txt, which the Rust code uses too. The hash function is passed in. The two sides agree on what they leave out: the chip's revisions and the segments' addresses, which only the loader looks at.
5. The order of a write: check the file whole; erase the slot; write all but the first 4 KB; read those back against what was checked; write the first 4 KB last, and read them back too. If the first comparison fails, the slot stays without a header. If the last one fails, that sector is erased again. The log says which. Only what the file needs is erased, in blocks of 64 KB. What an older and longer image leaves behind it is not read by the loader or the menu. So until the last write the slot has no image header, and is empty for the menu and the loader. A cut in the last write leaves a header with a wrong hash, which the loader does not start.
6. otadata and the record are not written. If otadata names the slot that is being written, the loader does what it does for an empty slot now, and a power-on opens the menu as always. What otadata, the record and the name should say afterwards is for ISW-17, with a slot that is on trial or was undone.
7. The code is in menu/main/card/, and only in a build with -DISW_CARD_TRIAL=1, which only tests/emulator makes. There the menu app takes an order from the partition coredump, as the test apps do: which file into which slot. Without the option no file of it is compiled, and the setting for the asserts belongs to that build alone. The size is measured again as soon as the check of the file is in, before the cuts are built on it.
8. tests/emulator/back.py: the trial build logs each erase and each write, with its place. The script applies them one by one to the flash as it was, starts the flash as it is before each, after each and with each one half done, and at the end compares the result with the flash that the emulator has. For each of the two slots, with otadata naming this one and the other. After a cut a start by hand opens the menu, and a wake starts what the loader has for an empty slot: each is a case of its own. Then the order is given again and ends as in an uncut run. The images are the test apps, 196 KB, so that each cut can be started: about 110 states for each of the four. The number and the time are written down before the run, and mind is told.
9. Files that must be refused, each with a flash that is unchanged after it: none on the card, no card, one byte changed, cut short, another chip, larger than the slot, a file system that is damaged. And a byte that changes between the check and the write, by an order of its own.
10. tests/emulator/card.py makes the cards in Python, FAT32 and exFAT beside its FAT16. They are looked at once with macOS's own fsck, by hand. CrossPoint 2.1.0 is written back once by hand too.
If ESP-IDF comes with another FatFs, the build stops, because ff.c compares its number with the one in ffconf.h.
Also here: a line in docs/proofs/p6-emulator.md that the emulated clock runs on over a restart, a sleep, a wake and a reset, from the review of ISW-46.

Not known, and a question for the maintainer before ISW-17 offers this to anybody: whether exFAT needs a licence from Microsoft for a project like this one. Not looked up yet. Without exFAT the menu would tell owners of such cards that it cannot read them, and the program would be 229,600 bytes.
Result: docs/proofs/p4-write-back.md, marked as the emulator's part.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Result: docs/proofs/p4-write-back.md. The menu app with this code is 233,760 of 253,952 bytes, the one for a reader 218,368 as before.
back.py: 862 starts, all as expected. keys.py 40 of 40, run.py 22 of 22, released.py 3 of 3, because card.py, the menu app's build and common/ changed. install.py, add.py, remove.py and chip.py were not run: no list of writes and nothing of the loader's own code changed.
The code is in menu/card/, a component of its own, and not in menu/main/card/ as the plan says: ESP-IDF needs that for what it requires. CI builds it, and looks that the program cannot write a card and that the menu app for a reader has none of it.
Two faults that are not found in this task's way: the back-and-forth of a card that is taken out in the middle is tested on a computer only, and the flash is never half erased in the emulator.
<!-- SECTION:NOTES:END -->
