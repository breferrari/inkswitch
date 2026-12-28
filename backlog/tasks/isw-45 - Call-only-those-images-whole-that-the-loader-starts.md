---
id: ISW-45
title: Call only those images whole that the loader starts
status: To Do
assignee: []
created_date: '2026-12-28T15:57:23Z'
updated_date: '2026-12-28T16:13:16Z'
field_updated_at:
  content: '2026-12-28T16:13:16.966Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies: []
ordinal: 41000
workflow_history:
  - at: '2026-12-28T15:57:25Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
From inkslate's review of ISW-44, read in ESP-IDF v5.5.5. The installer calls some images whole that the loader refuses, so such a one could be the firmware that stays. Then only the boot menu would start. The other way round none was found: what the installer calls damaged, the loader refuses too.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 An image whose hash byte is neither 0 nor 1 is taken as one with a hash, as ESP-IDF does
- [ ] #2 An image without a hash is checked by its checksum
- [ ] #3 An image for another chip than the reader's is not whole
- [ ] #4 The shared C code and the Rust code agree on each case, on the same test data
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Read the usage text and the contract of add again when this is built: 'the one without a whole firmware' uses the installer's own meaning of whole.
<!-- SECTION:NOTES:END -->
