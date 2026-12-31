---
id: ISW-132
title: Shape the support for the BOOX Picco
status: To Do
assignee: []
created_date: '2026-12-31T16:01:23Z'
updated_date: '2026-12-31T17:08:48Z'
field_updated_at:
  content: '2026-12-31T17:08:48.059Z'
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
The maintainer decided on 2026-12-31 that the Picco gets two firmwares of other projects, and a restore to the state as sold with the maker's own (decision-30). docs/research/2026-12-31-boox-picco.md has what is known, and what was seen in an emulated Picco. Nobody of this project saw a real one. Parked on 2026-12-31 until the first release is out.

First to decide: does inkswitch replace the maker's loader and table, as on the X4 Pro, or does it leave everything below 0xE0000 as sold? In the emulator both loaders start a released CrossPoint and CrossInk from two slots inside the maker's app area, and the maker's loader does so under a table that is not its own, with its recovery app as the fallback. The menu app cannot hand over from inside the app area: that way takes a loader of its own there, as PiccoLoader has it, and none is built.

The emulator comes first. The note lists what it can still answer: the maker's full package written back over two firmwares, an update that a firmware starts by itself, the installer against the emulated Picco. A full backup written back gave the same bytes there. What only a real Picco can show is one short list in the note, and it holds up neither the spec nor the plan. It comes before the first write to a reader (principles II and III).

Also open: the power latch that has to go high early; two kinds of panel, touch chip and charger, and a touch driver for each; equal or uneven slots; what keeps an update of one firmware from writing over the other.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The maintainer approved the spec
- [ ] #2 The maintainer approved the plan
- [ ] #3 The plan is split into tasks
<!-- AC:END -->
