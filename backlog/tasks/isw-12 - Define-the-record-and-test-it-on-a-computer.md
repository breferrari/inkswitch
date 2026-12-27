---
id: ISW-12
title: Define the record and test it on a computer
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:06Z'
updated_date: '2026-12-27T23:36:59Z'
field_updated_at:
  status: '2026-12-27T23:36:59.037Z'
  assignee: '2026-12-27T23:26:51.124Z'
  content: '2026-12-27T23:36:59.037Z'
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
decisions:
  - decision-5
ordinal: 12000
workflow_history:
  - at: '2026-12-27T22:54:08Z'
    status: To Do
  - at: '2026-12-27T23:26:51Z'
    from: To Do
    status: In Progress
  - at: '2026-12-27T23:36:59Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In common/: the record of data-model.md, two copies, the newer valid one counts, a write goes to the other. Tests for a cut write, a bad crc, a later version (FR-005, FR-016).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test shows that a write cut at any byte leaves the older record readable
- [x] #2 The format is one definition used by the loader and the menu app
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. **The format, once, in `common/include/isw_record.h`.** Fixed offsets, little-endian, written and read byte by byte, so that no compiler decides the layout: magic, version, length, sequence, chosen slot, mode, failed starts, layout changed, the two sequence numbers of otadata as last seen, and for each slot the name (32 bytes), the version (32 bytes) and the SHA-256. The CRC is last and covers everything before it. The fields are those of data-model.md.
2. **Pure functions on bytes,** without flash access: encode, decode, and choose between two sectors. They say which sector counts and which one the next write goes to. The caller erases and writes. So the same code runs in the loader, in the menu app and in the tests.
3. **What a sector can be:** valid, empty or damaged, or from a later version. It is from a later version only if the magic is right, the version is higher, the length fits the sector and the CRC is right over that length. Everything else with a high version number is damaged. A later version is reported as that and its fields are not read. One answer says all of it, as an enum and two sector numbers: a record was found, a record was found with a later version beside it, there is none, or there are only later versions, with the sector that counts and the sector for the next write. No caller works that out again, and none gets a made-up choice. What the loader does with each is ISW-14's to settle. The reviews' reading: with a later version anywhere it opens the boot menu, which says so (ISW-16), because our own record may then hold an old choice. The next write goes to a sector that does not hold our newest valid record, always: a sector with a later version counts for this like an empty one. So a write never puts our only record at risk, and there is always a sector to write to, which FR-005 needs ("A choice MUST last until the next choice"). The price is a later version's record, and the spec promises nothing about that one. An install writes an empty record, so this state only comes from parts of two versions on one reader.
4. **Tests first, on a computer** (FR-005, FR-016):
   - flash as it behaves: an erase sets bits, a write only clears them, and an erase that was cut may leave any mix. A write cut at every byte, and an erase cut at every byte and with mixed bits: the older record is read each time
   - every single changed bit is noticed
   - a later version beside our only valid record: the later one is overwritten, and a cut at every byte leaves ours readable. A later version in both sectors: the write goes to the first sector, a fixed one because their fields are not read, and the choice is read back after it
   - both sectors empty, both valid, equal sequence numbers with different contents, where the first sector counts, and a sequence number that wraps
   - a high version number with a wrong CRC is damaged, not a later version
   - a slot number or a mode that does not exist is refused even with a right CRC
5. **Shared test data:** `common/testdata/record-v1.bin`, checked byte for byte by the C test. The Rust side checks the same file when the installer first reads a record.
6. **One component for both firmware projects.** `common/` becomes an ESP-IDF component that `bootloader/` and `menu/` both use, in place of the path to a source file that `menu/` has now. Both call the decoder, so that the build proves criterion 2. The loader does not act on the record yet: that is ISW-14. Its size is checked in the same run. The SHA-256 is stored and not computed here.
7. data-model.md gets the offsets, the length field, that the loader and the menu app are installed together because they read one format, and what happens with a later version.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
44 checks on a computer, with sanitizers. Ten faults planted in the code were each caught. In the emulator the loader and the menu app read the same record in nine cases. The loader is 21,728 bytes of 32,768. The loader reads the record at each start and only logs it: acting on it is ISW-14.
<!-- SECTION:NOTES:END -->
