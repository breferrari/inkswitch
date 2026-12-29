---
id: ISW-67
title: Compare the fuse block's revision in the installer too
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T02:40:39Z'
updated_date: '2026-12-29T12:34:48Z'
field_updated_at:
  status: '2026-12-29T12:34:48.503Z'
  assignee: '2026-12-29T11:51:52.110Z'
  content: '2026-12-29T12:34:48.503Z'
labels:
  - finding
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-39
references:
  - specs/001-boot-menu/contracts/installer-cli.md
ordinal: 59000
workflow_history:
  - at: '2026-12-29T02:40:44Z'
    status: To Do
  - at: '2026-12-29T11:51:52Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T12:32:09Z'
    checked: {ac: [1, 2]}
  - at: '2026-12-29T12:34:48Z'
    from: In Progress
    status: Done
    checked: {ac: [3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The loader refuses an image that asks for another revision of the chip's fuse block. The menu compares it before it writes a slot (ISW-17). add and restore --other-reader compare only the revision of the chip. So they can write a firmware that the loader then does not start. Found in the review of ISW-39, as a follow-up of ISW-45. The value is in two fuse registers of the ESP32-S3, and the installer reads fuse registers already in check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test case has an image for another revision of the fuse block, and add refuses it before anything is written
- [x] #2 restore --other-reader refuses a backup with such a firmware
- [x] #3 Installer and menu give the same answer for the same test data
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The rule is ESP-IDF v5.5.5's, bootloader_common_check_efuse_blk_validity: an image names a lowest and a highest revision of the fuse block in its app description (bytes 176 to 179); 0 and 65535 mean none; the highest does not count when a fuse says so. The same holds for the chip's own highest revision, whose fuse add and restore do not know today. The released CrossPoint 2.1.0, CrossInk 2.1.0 and HA Paper 0.3.1 each name no lowest and 199 as the highest.
2. core/chip.rs, three more fuse words: EFUSE_RD_REPEAT_DATA4 (0x60007040, bits 0 and 1 lift the two highest revisions), EFUSE_RD_MAC_SPI_SYS_3 (0x60007050, bits 24 to 26, the minor number) and EFUSE_RD_SYS_PART1_DATA4 (0x6000706C, bits 0 and 1, the major number). Not among them: the address (0x44 and 0x48) and the optional unique id (0x5C to 0x68). Only the number and the two bits are kept. No raw word goes into a report, a note, a description beside a backup or a log. A test holds that check's output and the description have none of it.
3. A word that cannot be read is no refusal of check: a plain restore never asks for it, and it is the way back. The revision is then unknown, and add and restore --other-reader refuse, as for the chip's own revision.
4. core: one function that says whether an image may go to a reader with these revisions, used by add and by restore's between. Tests first: the block too low, too high, the highest lifted by the fuse and not lifted, for the block and for the chip, and no limit named.
5. common/testdata/revisions.txt: cases of the chip's revisions, the limits of an image, and the two fuses. The installer's tests, the real loader in run.py and the menu in put_back.py each have to give the answer in it: criterion 3. The emulator's fuses can be set.
6. The contract's rows of add and restore, and what check reads. chip.py for add and other_reader, because check asks esptool for more.
Left out: install and update do not compare the loader and the menu app of our build. They are built by ESP-IDF with its own limits, the same as the firmwares above.
No change to the loader or the menu. Nothing new is written to a reader.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The installer, the loader and the menu app gave the same answer to the 13 cases of common/testdata/revisions.txt, on 2026-12-29. In a first run of put_back.py one of them and one older case ran into the time limit, with the right lines right after it. A second run, with nothing else on the computer, passed whole.
<!-- SECTION:NOTES:END -->
