---
id: ISW-67
title: Compare the fuse block's revision in the installer too
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T02:40:39Z'
updated_date: '2026-12-29T11:54:41Z'
field_updated_at:
  status: '2026-12-29T11:51:52.110Z'
  assignee: '2026-12-29T11:51:52.110Z'
  content: '2026-12-29T11:54:41.437Z'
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
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The loader refuses an image that asks for another revision of the chip's fuse block. The menu compares it before it writes a slot (ISW-17). add and restore --other-reader compare only the revision of the chip. So they can write a firmware that the loader then does not start. Found in the review of ISW-39, as a follow-up of ISW-45. The value is in two fuse registers of the ESP32-S3, and the installer reads fuse registers already in check.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test case has an image for another revision of the fuse block, and add refuses it before anything is written
- [ ] #2 restore --other-reader refuses a backup with such a firmware
- [ ] #3 Installer and menu give the same answer for the same test data
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The rule is ESP-IDF v5.5.5's, bootloader_common_check_efuse_blk_validity: an image names a lowest and a highest revision of the fuse block in its app description (bytes 176 to 179); 0 and 65535 mean none; the highest does not count when a fuse says so. The same holds for the chip's own highest revision, whose fuse add and restore do not know today.
2. core/chip.rs: three more fuse words to read, 0x60007040 (the two bits that lift a highest revision), 0x60007050 (minor) and 0x6000706C (major). They hold neither the address nor a key. check reads them; one that cannot be read is no refusal of check, and add and restore --other-reader then refuse an image that names a limit.
3. core: one function that says whether an image may go to a reader with these revisions, used by add and by restore's between. Tests first: the block too low, too high, lifted by the fuse, not known, no limit named.
4. common/testdata/whole.txt: a case with a lowest block revision that no chip has. The installer refuses it, the real loader in run.py does not start it, and back.py's menu refuses it: that is criterion 3.
5. The contract's rows of add and restore, and check's list of what it reads. chip.py for add and other_reader, because check asks esptool for more.
No change to the loader or the menu. Nothing new is written to a reader.
<!-- SECTION:PLAN:END -->
