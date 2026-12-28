---
id: ISW-45
title: Call only those images whole that the loader starts
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T15:57:23Z'
updated_date: '2026-12-28T16:39:45Z'
field_updated_at:
  status: '2026-12-28T16:39:37.163Z'
  assignee: '2026-12-28T16:22:22.147Z'
  content: '2026-12-28T16:39:45.544Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies: []
ordinal: 41000
workflow_history:
  - at: '2026-12-28T15:57:25Z'
    status: To Do
  - at: '2026-12-28T16:22:22Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T16:39:37Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From inkslate's review of ISW-44, read in ESP-IDF v5.5.5. The installer calls some images whole that the loader refuses, so such a one could be the firmware that stays. Then only the boot menu would start. The other way round none was found: what the installer calls damaged, the loader refuses too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 An image whose hash byte is neither 0 nor 1 is taken as one with a hash, as ESP-IDF does
- [x] #2 An image without a hash is checked by its checksum
- [x] #3 An image for another chip than the reader's is not whole
- [x] #4 The shared C code and the Rust code agree on each case, on the same test data
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
What the loader checks, read in ESP-IDF v5.5.5 (esp_image_format.c, bootloader_common_loader.c): the chip, the revisions, the segments, the checksum of every image, and the hash if the header's byte is not zero. The installer never looks at the checksum, also not for an image with a hash, and takes a hash only if that byte is 1.

1. image.rs and isw_image.c: any value but 0 means that a hash follows. Cases for 2 and 255 in images.txt, which both read.
2. Image::starts(): the checksum has to fit too, with a hash and without one. It is 0xEF and every byte of the segments' data, combined with XOR.
3. starts() gets the chip it has to be for from its caller, and does not take any chip that the crate knows. Today that is one chip, so nothing changes on a reader. It keeps the rule when a second one comes.
4. The menu app does not read a whole image, so it has no checksum of its own. esp_ota_set_boot_partition() checks the image when the owner chooses it. So criterion 4 is about the header's byte, and the rest is compared with the loader itself:
5. run.py gets images that the installer's tests have too, in the chosen slot of the emulated reader: hash byte 2 with a right and with a wrong hash, no hash with a right and with a wrong checksum, a right hash over a wrong checksum, and another chip. Both have to say the same of each.

Not taken: the revision of the firmware that stays. The loader ignores the highest revision if a fuse of the chip says so, and the installer does not read that fuse. If it called a firmware that works not whole, add would write over it. That is the worse mistake. Also not taken: the load addresses of the segments, which the loader checks and which no copying damages without the checksum showing it.

add_lists.txt must not change. The made images of the tests get a right checksum, which they do not have today, so the hashes in that file may change and nothing else.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read the usage text and the contract of add again when this is built: 'the one without a whole firmware' uses the installer's own meaning of whole.

- The loader checks the checksum of every image, also of one with a hash. So the installer does too.
- common/testdata/whole.txt has ten kinds of image. The installer's tests and run.py both make them, and the installer and the real loader agree on each. docs/proofs/what-counts-as-whole.md has the table, what each command does with an image that is not whole, and what was not shown.
- Criterion 4: the C code and the Rust code agree on the header's byte, in images.txt. The C code reads no whole image, so it has no checksum: ESP-IDF checks the image when the owner chooses it in the menu.
- add_lists.txt changed in one commit of its own, in hashes only, when the made images got a right checksum. The rules changed no line of it.
- A piece of a firmware without a hash is now told from a whole one by its checksum, but for one in about 256. The rule for that chance stays, and add's sentence about a file without a hash says what the checksum is worth.
- The usage text and the contract of add were read again: whole now means what the loader starts, so they stay as they are.

- The contract says once what whole means, and what the loader asks beyond that.
<!-- SECTION:NOTES:END -->
