---
id: ISW-15
title: Make the loader notice an update and count failed starts
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:13Z'
updated_date: '2026-12-28T09:49:54Z'
field_updated_at:
  content: '2026-12-28T09:41:24.775Z'
  status: '2026-12-28T09:49:54.994Z'
  assignee: '2026-12-28T09:49:54.994Z'
labels:
  - phase-2
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-14
  - ISW-8
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 15000
workflow_history:
  - at: '2026-12-27T22:54:15Z'
    status: To Do
  - at: '2026-12-28T09:49:54Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
bootloader/: cases 4 and 5 of plan.md. otadata or an image differs from the record: start what otadata names, and note that the layout changed. Three failed starts in a row: the menu app (FR-006, FR-014).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, after a simulated update the next reset opens the menu app with the layout marked changed
- [ ] #2 An app that never confirms leads to the menu app at the fourth start
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-5 and the review of ISW-12: the loader does not write the record on a wake, or a sector wears with every sleep. ESP-IDF's own fallback starts another slot without telling anybody, so our rules come before it (docs/proofs/p6-emulator.md).

From ISW-14: a restart by software goes on with otadata's slot, so an update finishes without the boot menu. A firmware that crashes at every start never reaches the menu by itself until the count of this task is there. The Reset button does open it. Settle the rollback: CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE is off in our loader.

From the review of ISW-16: a changed otadata alone is not an update, because the menu app writes it too, and a cut may come before the record. An update is a changed SHA-256 in a slot. The menu app already gives such an image its name and version, and writes otadata_seen with each record. It does not touch layout_changed.
<!-- SECTION:NOTES:END -->
