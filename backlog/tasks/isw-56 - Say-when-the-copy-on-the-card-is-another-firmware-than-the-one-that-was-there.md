---
id: ISW-56
title: Say when the copy on the card is another firmware than the one that was there
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:10Z'
updated_date: '2026-12-29T15:16:45Z'
field_updated_at:
  status: '2026-12-29T15:16:45.459Z'
  assignee: '2026-12-29T14:58:20.679Z'
  content: '2026-12-29T15:16:45.459Z'
labels: []
milestone: 001-boot-menu
dependencies:
  - ISW-17
ordinal: 49000
workflow_history:
  - at: '2026-12-28T23:30:15Z'
    status: To Do
  - at: '2026-12-29T14:58:20Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T15:16:45Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ISW-17 writes a displaced firmware back from a file on the card. Everything that can write to the card can change that file, an app in a firmware included. The record has room for a SHA-256 for each slot. Compare the file with the one that was displaced, and say on the screen whether it is the same. Another file is not refused: an owner may put a newer version there. An image without a SHA-256 of its own cannot be compared, and the menu says that too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 In the emulator, the menu tells the same file, another version and a file that cannot be compared apart, before it writes
- [x] #2 Nothing is written before the owner confirms
- [x] #3 If the record keeps the SHA-256 of the displaced firmware, its format, the test data in C and Rust and an older record without it are covered
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. The record gets the SHA-256 of the displaced firmware, as version 2 of its format: 284 bytes, the new field before the CRC. Version 2 is written only while that hash is known. Otherwise the record stays version 1, byte for byte, so an older menu app on a reader still reads what a newer installer writes. A version 1 is read as before, with the hash unknown. 2. isw_identity_update keeps the hash when it keeps the name. Putting it back clears both. 3. common/ decides: the same, another one, or not known, with tests on a computer. Not known: an image without a hash of its own, or a record of version 1. 4. The question of the menu says which of the three it is, before the yes. Nothing is refused for it. 5. The same record in Rust, against the same new test file, record-v2.bin, made by a script of its own. 6. Emulator: put_back.py has a case for each of the three, and one with an old record. 7. data-model.md and plan.md say so, and the stale 220 bytes go.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
In docs/proofs/put-back-in-the-emulator.md, under 'Whether it is the same firmware'. The same means: the hash that the menu app has just checked over the whole file is the one in the record. A file with its old end and other bytes is damaged, and refused before. The hash comes into the record with the name, from the installer or from the end of the image that the menu app found in the slot, and that one was not checked over the slot. An earlier menu app, of 9ec12a5, on a record of version 2 and the older one beside it: found 3, both names right, the overwritten one named and not offered, and nothing written. An earlier installer refuses add there (RecordLater), as its tests have it for any later version.
<!-- SECTION:NOTES:END -->
