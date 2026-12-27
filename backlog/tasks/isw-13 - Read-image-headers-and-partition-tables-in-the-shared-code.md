---
id: ISW-13
title: Read image headers and partition tables in the shared code
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:08Z'
updated_date: '2026-12-27T23:42:55Z'
field_updated_at:
  status: '2026-12-27T23:42:55.977Z'
  assignee: '2026-12-27T23:37:41.374Z'
  content: '2026-12-27T23:42:55.977Z'
labels:
  - phase-2
  - US1
milestone: 001-boot-menu
dependencies:
  - ISW-4
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 13000
workflow_history:
  - at: '2026-12-27T22:54:10Z'
    status: To Do
  - at: '2026-12-27T23:37:41Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T23:42:55Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In common/: name, version and SHA-256 of an app image, and a partition table, from bytes. Tests with the headers of released images as data, not the images. No firmware name in the logic (FR-003, FR-017, Principle V).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Tests read the name and version from the headers of two different released firmwares
- [x] #2 No model or firmware is named outside profiles/ and the test data
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Seen while planning, on 2026-12-28, in the first bytes of released images: many firmwares for ESP32-S3 readers do not name themselves in the app description. It says `arduino-lib-builder` and that library's version, and so do both slots of the maintainer's reader. Others do name themselves. This task reads what the image says and guesses nothing. What the boot menu shows for such a firmware is an open question on ISW-16, for the maintainer.

1. **`common/include/isw_image.h`:** from the first 288 bytes of an app image: the chip id, and the name and the version from the app description. It tells apart no image (erased, or another first byte), an image without a description, and one with it.
2. **Its length and its SHA-256:** the hash stands behind the last segment, so the segment headers have to be walked. The code asks for bytes through a function that the caller gives, so it works on flash, on a file and in a test. It returns the length and the hash that the image carries, and says if there is none. It computes no hash. An image that does not end inside its slot is refused, whatever its numbers say.
3. **`common/include/isw_table.h`:** a partition table from its bytes: the entries in order, and the search for one by type and subtype. Refused: an entry with a wrong magic before the end, one that leaves the flash or overlaps another, and more than fit. The MD5 entry is told apart from a partition and not checked here, because ESP-IDF checks it before it starts anything.
4. **The loader** finds the record's partition with that search, in place of its own loop. Its size is checked in the same run.
5. **Test data, not images:** for each released image a small text file in `common/testdata/images/`, with its source, its SHA-256 as published, and only the bytes that are read: the head, the segment headers and the hash at the end. Two different firmwares that name themselves, and one that does not. The table that `profiles/` describes, as ESP-IDF builds it.
6. **Tests first.** Besides the released ones: every length of a cut head, segment lengths that overflow or leave the slot, a table with each fault of step 3. With sanitizers, and with planted faults that have to be caught.
7. No model and no firmware is named in the code. A check in the test looks for the names in the test data in `common/src`, `common/include`, `bootloader/` and `menu/` (principle V).
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
59 checks over 20 images and 18 tables, with sanitizers. 19 planted faults were each caught, one of them only after a case was added for it. Three released images are in the test data, one of which does not name itself. The loader finds the record with the new code: 22,160 bytes of 32,768, and about 28 KB of its memory left. The emulator's nine cases still pass.
<!-- SECTION:NOTES:END -->
