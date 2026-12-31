---
id: ISW-132
title: Shape the support for the BOOX Picco
status: To Do
assignee: []
created_date: '2026-12-31T16:01:23Z'
updated_date: '2026-12-31T16:05:35Z'
field_updated_at:
  content: '2026-12-31T16:05:35.243Z'
labels: []
dependencies: []
references:
  - docs/research/2026-12-31-boox-picco.md
decisions:
  - decision-30
ordinal: 115000
workflow_history:
  - at: '2026-12-31T16:01:25Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The maintainer decided on 2026-12-31 that the Picco gets two firmwares of other projects, and a restore to the state as sold with the maker's own (decision-30). docs/research/2026-12-31-boox-picco.md has what is known. Nobody of this project saw one.

First to decide: does inkswitch replace the maker's loader and table, as on the X4 Pro, or does it leave everything below 0xE0000 as sold and start from inside the app partition, as PiccoLoader does? If they stay, the maker's page, its recovery app and the tools of other projects go on working, and a reader whose slots are broken should still reach the recovery screen. If they are replaced, that is gone, and no key is known that leads into download mode.

Before a profile: no source shows a full backup or the maker's full package written back to a Picco, so the way back has to be tried first (principle II). The commands of the note, run on a real Picco by its owner, come before the plan.

Also open: the power latch that has to go high early; two kinds of panel, touch chip and charger; equal or uneven slots.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the spec
- [ ] #2 The maintainer approved the plan
- [ ] #3 The plan is split into tasks
<!-- AC:END -->
