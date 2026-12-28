---
id: ISW-19
title: Make the installer back up and verify
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:23Z'
updated_date: '2026-12-28T23:31:59Z'
field_updated_at:
  status: '2026-12-28T23:31:59.138Z'
  assignee: '2026-12-27T23:59:02.099Z'
  content: '2026-12-28T23:31:59.138Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-18
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
ordinal: 19000
workflow_history:
  - at: '2026-12-27T22:54:25Z'
    status: To Do
  - at: '2026-12-27T23:59:02Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T00:06:17Z'
    from: In Progress
    status: To verify
    checked: {ac: [1]}
  - at: '2026-12-28T23:31:59Z'
    from: To verify
    status: Done
    checked: {ac: [2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'inkswitch backup' and 'check --backup', as the contract has them. The core compares the file's hash with the chip's MD5 and writes the description. The adapter reads (FR-008).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A backup whose file was changed afterwards fails its check
- [x] #2 On a reader, a backup equals the file of proof P1
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
No reader is used. Criterion 2 needs one, so the task ends in To verify, and says what to try.

1. **`inkswitch backup <file>`** first runs the whole of `check`. It goes on with a reader that has a reason to refuse a write, as long as the whole flash can be read, and says that nothing can be installed there: a backup of an odd reader is worth having. If flash encryption is on, it says that the file holds the encrypted bytes, and is no backup of what the owner reads. It reads the flash with `read-flash` over the whole size, then compares it with `verify-flash`, which uses the chip's own MD5. Both have `--after no-reset`, so no firmware runs in between. The restart follows, also after a failure. With secure download mode on there is no read, and the message says that. esptool shows no progress to another program, so this one says every ten seconds that it is still reading: more than a minute of silence looks like a hang.
2. **The file is whole or it is not there.** It is written beside its place as `<file>.unchecked`, and gets its name after the comparison passed. The order: read, sync to the disk, hash, compare with the chip, name, description. The name is given with a hard link, which fails if the name exists by then. Where the disk has no hard links, a look before the rename has to do. That file already holds the whole flash. So it is made with rights for its owner only (0600) from the first byte, and removed on every failure that the program lives through. If one is there from an earlier run, the program names it, says what it holds, and stops: the owner deletes it. On a system without such rights, the folder's own rights hold, and the warning says so. The tests claim the rights only on Unix. A file that exists is never overwritten. The program says before it reads that the file holds saved networks and passwords and must not be shared.
3. **The description** is a TOML file beside it, as data-model.md has it. The core writes and reads it, and works out the SHA-256 (one more dependency, `sha2`, of the same family as `md-5`). It also says that the comparison passed, and with which esptool. As data-model.md says, it holds the MAC address, by which a restore can tell another reader's backup. It is taken from esptool's output in the one place that writes the description. A test looks for the stand-in's address in everything the program prints, failures included. The file is for its owner only too, and says in its first line that it is private. A hash in place of the address would hide nothing: half of an address is the maker's, and the other half has 16 million values to try.
4. **`check --backup <file>`** needs no reader. It says whether the file has the length and the SHA-256 of its description, and what is in it: the same rules as for a reader, asked of the file. The file has nvs in it, and nothing of that is printed or kept. With a missing or damaged description the backup fails its check. The contract says what this proves: the file is the one its description describes. It does not prove who made either.
5. **esptool's list** grows by `verify-flash`, which reads. The whole argument list is held by a test, with `keep` for flash mode, frequency and size: anything else changes the image's header before the comparison, and a good backup would fail.
6. **From the review of ISW-18:**
   - An esptool before 5 calls itself `esptool.py v4.x`. It is told that it is too old, and not that its answer cannot be read.
   - The folder for pieces of flash is made for its owner only.
   - A test with the three fuses of the locked unit in research-installer.md, section 4, marked as made: each raises its own lock and no other.
   - The first data word of the fuses, at 0x60007030, is read too. `DIS_FORCE_DOWNLOAD` and `DIS_USB_OTG` are reported and are no reason to refuse: the first means that download mode may need the buttons, which matters after a write that was cut off. It was not read from a reader, so its value in the test data is made, and ISW-7 reads it with the write-protect word.
   - A comment says that the `flash-id` format was not seen from a reader yet. ISW-7 saves that output, with the MAC address replaced.
   - The contract says that whoever names a program with `--esptool` vouches for it, and that a reader which was put into download mode by its buttons may need its reset button at the end.
   - A line on ISW-20: our loader is known by a text, which another could carry. Before `install` or `remove` decides from that, use the description that ESP-IDF puts into a bootloader. And a write gets a function of its own, which never tries again.
7. **Tests first,** against the made reader and the stand-in: one changed byte at the beginning, in the middle and at the end, a file that is cut or longer, a changed, missing or foreign description, a read that fails, a comparison that fails, a target that exists, a full folder path that does not exist, and the rights of each file. No test writes a file with a real reader's bytes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To try, for criterion 2, with the owner's yes, because it uses the reader. It only reads:
1. Connect the reader and run `inkswitch backup <file>`. The file goes outside any repository, because it holds saved networks.
2. Compare the file with that of proof P1, sector by sector. They can only be equal byte for byte if the reader was not used in between: P1 itself saw nvs change through normal use. So every sector outside nvs and otadata has to be equal, unless a firmware was updated, and a difference has to be explained.
3. Run `inkswitch check --backup <file>`, and write down how long the backup took.

Shown without a reader: 47 Rust tests, and 25 planted faults that were each caught, two of them only after a test was added. The real esptool 5.7.0 takes the argument list of the comparison, tried on a port that does not exist.

Criterion 2, on 2026-12-29: the file that inkswitch backup made before the first install was compared with the second day's file of proof P1, sector by sector. The loader, the table, otadata, both slots and all behind them are equal. Three sectors of nvs differ, 0x9000, 0xA000 and 0xD000, most likely because the reader was used in between. The command took 91 s, and check --backup passed (docs/proofs/install-on-a-reader.md).
<!-- SECTION:NOTES:END -->
