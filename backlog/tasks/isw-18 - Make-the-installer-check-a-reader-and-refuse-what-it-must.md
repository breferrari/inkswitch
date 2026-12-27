---
id: ISW-18
title: Make the installer check a reader and refuse what it must
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:20Z'
updated_date: '2026-12-27T23:55:49Z'
field_updated_at:
  status: '2026-12-27T23:55:49.982Z'
  assignee: '2026-12-27T23:43:26.347Z'
  content: '2026-12-27T23:55:49.982Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-4
  - ISW-6
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
decisions:
  - decision-4
ordinal: 18000
workflow_history:
  - at: '2026-12-27T22:54:22Z'
    status: To Do
  - at: '2026-12-27T23:43:26Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T23:55:49Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'inkswitch check' and the refusals of contracts/installer-cli.md. The core decides from what a reader answered: chip, security state including the USB and download-mode fuses, table and slots. It has no access to hardware and builds for wasm32. The adapter in installer/cli runs a fixed list of esptool commands, which is the only way to esptool and holds no command that writes a fuse. Tests of the core run against recorded answers of a reader (FR-010, FR-012, decision-4).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tests cover an unknown table, a set security bit, and a reader that is not found
- [x] #2 A test fails if the list of allowed esptool commands gains one that can write a fuse
- [x] #3 installer/core builds for wasm32 in CI, and has no dependency that touches a serial port or a file
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
No reader is used. `check` only reads, but the first run on a reader is the owner's to allow, and none of the criteria needs it. Of the reader in docs/proofs/p1-read-restore.md, the test data holds only its chip and revision, flash size, security information and three fuse words: DATA1, DATA2 and DATA3 at 0x60007034, 0x60007038 and 0x6000703C. That proof has all three already. By esptool's definitions the MAC address begins at 0x60007044 and the keys come after it, so none of the three holds either. The fourth word that `check` reads is the write-protect word at 0x6000702C. It was not read from that reader, so its value in the test data is made, and marked as made.

**No byte of a reader's flash goes into the repository.** The flash part of every test answer is made from what is here already: the table from `profiles/` as ESP-IDF builds it, the image heads in `common/testdata/`, and 0xFF elsewhere. The range up to 0x11000 has nvs in it, where saved networks are. `check` therefore reads 0x0 to 0x9000, and never nvs. It does not read otadata either: none of its answers needs it. No test needs a reader's own bytes. The test data says how it was made.

1. **`installer/core`, what it is given and what it says.** A caller hands it what a reader answered: chip and revision, flash size, security information, fuse words, the flash from 0x0 to 0x9000, without nvs, and of each app slot the header, the segment headers and the end, where the SHA-256 stands. The core says which range it needs next, because each segment header says where the next one is. It answers with the reader (profile, table as shipped or as installed, what is in each slot, whether inkswitch is there and whole) or with every reason to refuse, not only the first.
2. **Formats in Rust:** app image, partition table with its MD5, and the record, each against the same files in `common/testdata/` as the C code. A table whose MD5 is wrong is refused here, because writes are decided from it.
3. **Reasons to refuse** (FR-010, contracts/installer-cli.md): no reader found, more than one found, a chip or a flash size that no profile has, a flash id whose size does not match, a table that is neither the shipped nor the installed one, a table whose MD5 is wrong, security information or fuse words that cannot be read (never taken for "nothing is set"), an esptool that is missing or older than 5.7, and each lock of research-installer.md, section 4, by its name: secure boot, flash encryption, secure download mode, download mode off, USB off, USB download off. A locked reader mostly shows as "not found", so that message says so. A write-protected fuse is reported and is no reason to refuse. `check` also names what a later write has to stop for: a loader at 0x0 that is neither ours nor known, and inkswitch half installed: our loader with the shipped table, our table with a shipped loader, no menu app, or no record partition. A shipped loader is known by its SHA-256 in the profile. That field stays empty for now, because the only value at hand comes from the owner's private backup: until the owner allows it, such a loader is reported as not known. A chip revision that the profile does not list is reported too. A reader that is there but runs its firmware gets the way to download mode explained. The battery cannot be read over USB, so ISW-20's question before a write has to say "charged and on the cable".
4. **Profiles are data.** The core reads the TOML text that it is given and names no model (principle V). The chip's fuse layout is in the core, by chip, with a comment that names where it comes from, and is tested against the known answer of a reader with nothing set.
5. **The only way to esptool.** The core has a closed list of operations: security information, flash id, read one of the four named fuse words, read a range of the flash. `installer/cli` turns each into the whole argument list of `esptool`, in one place, and starts nothing else. Nothing from a file or from the user gets into it but the port, a path, and numbers the core made: no text of a profile ever does. The port has to be one that the system lists. What `check` is given cannot express a write at all: writing is a type of its own, which comes with ISW-20.
   - A test compares the whole argument list of each operation with what is expected, options included. Another holds the commands that this may ever name: those that read, and later `write-flash` and `verify-flash`, in fixed shapes: without `--force`, `--encrypt` or `--erase-all`, and with flash mode, frequency and size only as `keep`. It fails for any other command, under its old name with underscores too. The test names what is refused: `espefuse`, `espsecure`, a shell, `write-mem`, `load-ram` and `run`, because writing a register or running code can burn a fuse too, `write-flash-status`, because some flash chips can be locked for good that way, and `erase-flash` and `erase-region`.
   - `read-mem` takes no address from outside the list. A flash range outside the flash is refused before esptool starts.
   - A test looks through the sources of the installer: one place starts a program.
6. **`inkswitch check`** in the command line, with exit codes 0, 1 and 2 as the contract has them. It asks for esptool 5.7 or later and says so if it is missing or older. It needs about 20 short commands, because an image has to be followed from segment to segment. Each has `--after no-reset`, so that the firmware does not run in between, and a last one restarts the reader, also after a failure. A read that fails is tried once more. The screen looks frozen meanwhile, and the program says so. The MAC address that esptool prints is not shown or kept. `check --backup` belongs to ISW-19, which defines the backup.
7. **Tests first.** The core against the recorded answers and against changed ones: each lock alone, an unknown table, a table with a wrong MD5, a flash that is too small, answers that are cut or empty. The command line against a stand-in for esptool that only knows the listed commands and fails on any other.
8. **CI:** the core for wasm32 as before, and a check that the core's dependencies are the ones on a short list: TOML and MD5, nothing that opens a port or a file. A test also looks through the core's sources for `std::fs`, `std::net`, `std::process` and `std::env`, which build for wasm32 and fail only when they run.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-13 and its review: installer/core reads the same formats in Rust and has to give the answers in common/testdata/images.txt and tables.txt. It also checks the table's own MD5, which the C code leaves to ESP-IDF, because the installer decides writes from a table. A carried SHA-256 is not proof of the bytes: a damaged image keeps it.

31 Rust tests, over every shared case of the C code and a made reader. 27 planted faults: 25 were caught at once, and the last two after a test was added for each. The list of esptool commands is COMMANDS in installer/cli/src/esptool.rs. Two of the planted faults put write-mem and an unknown command on it, and the test failed for both. The real esptool 5.7.0 takes each argument list, tried on a port that does not exist. Not run on a reader: the first run is for the owner to allow. The write-protect word and the flash bytes of the made reader are made.
<!-- SECTION:NOTES:END -->
