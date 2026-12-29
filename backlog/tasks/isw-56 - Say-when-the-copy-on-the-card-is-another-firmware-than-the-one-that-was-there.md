---
id: ISW-56
title: Say when the copy on the card is another firmware than the one that was there
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T23:30:10Z'
updated_date: '2026-12-29T15:40:20Z'
field_updated_at:
  status: '2026-12-29T15:16:45.459Z'
  assignee: '2026-12-29T14:58:20.679Z'
  content: '2026-12-29T15:40:20.012Z'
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
1. The record stays version 1, byte for byte. Behind it, in the same sector and only while it is known, is the SHA-256 of the displaced firmware with a CRC-32 that is tied to the record. An earlier menu app or installer reads the record as ever and loses the hash alone. The first plan was a version 2 of the record: see the notes. 2. isw_identity_update keeps the hash when it keeps the name. Putting it back clears both. 3. common/ decides: the same, another one, or not known, with tests on a computer. 4. The question of the menu says which of the three it is, before the yes. Nothing is refused for it. 5. The same in Rust, against the same new test file, record-v1-with-hash.bin, made by a script of its own. 6. Emulator: put_back.py has a case for each of the three, and one with an old record. 7. data-model.md and plan.md say so, and the stale 220 bytes go.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
In docs/proofs/put-back-in-the-emulator.md, under 'Whether it is the same firmware'. The same means: the hash that the menu app has just checked over the whole file is the one in the record. A file with its old end and other bytes is damaged, and refused before. The hash comes into the record with the name, from the installer, or from the end of the image that the menu app found in the slot. That one was not checked over the slot.
The first design was a version 2 of the record. An earlier menu app takes that for no record of its own, and with a version 2 in both sectors two choices there lost the owner's names and the overwritten firmware. Found in the review, tried in the emulator, and dropped. Now the hash is behind a record of version 1. ISW-77 asks whether decision-5 should change before a real version 2 comes.
A CRC over the whole record does not tie the hash to it: over something and its own CRC it is always the same. A test found that. It is over the record's CRC and the hash.
<!-- SECTION:NOTES:END -->
