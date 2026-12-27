---
id: ISW-12
title: Define the record and test it on a computer
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:06Z'
updated_date: '2026-12-27T23:26:54Z'
field_updated_at:
  status: '2026-12-27T23:26:51.124Z'
  assignee: '2026-12-27T23:26:51.124Z'
  content: '2026-12-27T23:26:54.178Z'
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
ordinal: 12000
workflow_history:
  - at: '2026-12-27T22:54:08Z'
    status: To Do
  - at: '2026-12-27T23:26:51Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In common/: the record of data-model.md, two copies, the newer valid one counts, a write goes to the other. Tests for a cut write, a bad crc, a later version (FR-005, FR-016).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A test shows that a write cut at any byte leaves the older record readable
- [ ] #2 The format is one definition used by the loader and the menu app
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. **The format, once, in `common/include/isw_record.h`.** Fixed offsets, little-endian, written and read byte by byte, so that no compiler decides the layout: magic, version, length, sequence, chosen slot, mode, failed starts, layout changed, the two sequence numbers of otadata as last seen, and for each slot the name (32 bytes), the version (32 bytes) and the SHA-256. The CRC is last and covers everything before it. The fields are those of data-model.md.
2. **Pure functions on bytes,** without flash access: encode, decode, and choose between two sectors. They say which sector counts and which one the next write goes to. The caller erases and writes. So the same code runs in the loader, in the menu app and in the tests.
3. **What a sector can be:** valid, empty or damaged, or from a later version. A record from a later version is reported as that and is never the one to overwrite, because it is not ours to lose. When there is no valid record the caller gets that answer, and no made-up choice.
4. **Tests first, on a computer** (FR-005, FR-016):
   - a write cut at every byte, over an erased sector, and an erase cut at every byte: the older record is read each time
   - every single changed bit is noticed
   - a later version, both sectors empty, both valid, equal sequence numbers, and a sequence number that wraps
   - a slot number or a mode that does not exist is refused even with a right CRC
5. **Shared test data:** `common/testdata/record-v1.bin`, checked byte for byte by the C test. The Rust side checks the same file when the installer first reads a record.
6. **One component for both firmware projects.** `common/` becomes an ESP-IDF component that `bootloader/` and `menu/` both use, in place of the path to a source file that `menu/` has now. Both call the decoder, so that the build proves criterion 2. The loader does not act on the record yet: that is ISW-14.
7. data-model.md gets the offsets, and what happens with a later version.
<!-- SECTION:PLAN:END -->
