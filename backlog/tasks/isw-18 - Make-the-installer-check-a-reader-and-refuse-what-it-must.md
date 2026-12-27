---
id: ISW-18
title: Make the installer check a reader and refuse what it must
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:20Z'
updated_date: '2026-12-27T23:44:39Z'
field_updated_at:
  status: '2026-12-27T23:43:26.347Z'
  assignee: '2026-12-27T23:43:26.347Z'
  content: '2026-12-27T23:44:39.194Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'inkswitch check' and the refusals of contracts/installer-cli.md. The core decides from what a reader answered: chip, security state including the USB and download-mode fuses, table and slots. It has no access to hardware and builds for wasm32. The adapter in installer/cli runs a fixed list of esptool commands, which is the only way to esptool and holds no command that writes a fuse. Tests of the core run against recorded answers of a reader (FR-010, FR-012, decision-4).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Tests cover an unknown table, a set security bit, and a reader that is not found
- [ ] #2 A test fails if the list of allowed esptool commands gains one that can write a fuse
- [ ] #3 installer/core builds for wasm32 in CI, and has no dependency that touches a serial port or a file
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
No reader is used. `check` only reads, but the first run on a reader is the owner's to allow, and none of the criteria needs it. The recorded answers are those of the reader in docs/proofs/p1-read-restore.md, without its MAC address.

1. **`installer/core`, what it is given and what it says.** A caller hands it what a reader answered: chip and revision, flash size, security information, fuse words, the first 0x11000 bytes of the flash, and the first 4 KB of each app slot. It answers with the reader (profile, table as shipped or as installed, what is in each slot, whether inkswitch is there and whole) or with every reason to refuse, not only the first.
2. **Formats in Rust:** app image, partition table with its MD5, and the record, each against the same files in `common/testdata/` as the C code. A table whose MD5 is wrong is refused here, because writes are decided from it.
3. **Reasons to refuse** (FR-010, contracts/installer-cli.md): no reader found, more than one found, a chip or a flash size that no profile has, a table that is neither the shipped nor the installed one, security information or fuse words that cannot be read, and each lock of research-installer.md, section 4, by its name: secure boot, flash encryption, secure download mode, download mode off, USB off, USB download off. A locked reader mostly shows as "not found", so that message says so. A write-protected fuse is reported and is no reason to refuse.
4. **Profiles are data.** The core reads the TOML text that it is given and names no model (principle V). The chip's fuse layout is in the core, by chip.
5. **The only way to esptool.** The core has a closed list of operations: security information, flash id, read one of the four named fuse words, read a range of the flash. `installer/cli` turns each into the arguments of `esptool`, in one place, and starts nothing else.
   - A test holds the list of esptool commands that this may ever name: those that read, and later `write-flash` and `verify-flash`. It fails for any other. `write-mem`, `load-ram` and `run` are refused with the fuse tools, because writing a register or running code can burn a fuse too.
   - `read-mem` takes no address from outside the list. A flash range outside the flash is refused before esptool starts.
   - A test looks through the sources of the installer: one place starts a program.
6. **`inkswitch check`** in the command line, with exit codes 0, 1 and 2 as the contract has them. It asks for esptool 5.7 or later and says so if it is missing or older. It needs about eight short commands. The MAC address that esptool prints is not shown or kept. `check --backup` belongs to ISW-19, which defines the backup.
7. **Tests first.** The core against the recorded answers and against changed ones: each lock alone, an unknown table, a table with a wrong MD5, a flash that is too small, answers that are cut or empty. The command line against a stand-in for esptool that only knows the listed commands and fails on any other.
8. **CI:** the core for wasm32 as before, and a check that the core's dependencies are the ones on a short list: TOML and MD5, nothing that opens a port or a file.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-13 and its review: installer/core reads the same formats in Rust and has to give the answers in common/testdata/images.txt and tables.txt. It also checks the table's own MD5, which the C code leaves to ESP-IDF, because the installer decides writes from a table. A carried SHA-256 is not proof of the bytes: a damaged image keeps it.
<!-- SECTION:NOTES:END -->
