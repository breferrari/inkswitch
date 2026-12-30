---
id: ISW-110
title: Warn before a system font takes the place of the other firmware
status: To Do
assignee: []
created_date: '2026-12-30T04:45:43Z'
updated_date: '2026-12-30T04:53:50Z'
field_updated_at:
  content: '2026-12-30T04:53:50.218Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-106
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 96000
workflow_history:
  - at: '2026-12-30T04:45:46Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The stock firmware writes a system font into the other slot, over the firmware that is there, and does not ask (docs/proofs/stock-update-in-the-emulator.md). An owner cannot see that coming. docs/updates.md and the text in profiles/releases.toml say it. The guide, docs/from-one-firmware-to-two.md, and the page do not. Not built before the maintainer's yes to question 1.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The guide says it where it speaks of what is good to know, with the way back
- [ ] #2 The page says it before the owner puts another firmware beside the stock firmware
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The proposed line without its promise, because a later update of the stock firmware may write the font again: "In XT Licorice, do not install a system font. It is written over the other firmware, without a question."
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T04:45:53Z

> Should the guide and the page warn that a system font installed in the stock firmware takes the place of the other firmware? Recommended: yes, in the guide as one line, and on the page as one sentence beside the stock firmware. Proposed line: "In XT Licorice, do not install a system font. It is written over the other firmware, without a question. inkswitch add brings that one back." Other: only docs/updates.md says it, as now.
<!-- SECTION:QUESTIONS:END -->
