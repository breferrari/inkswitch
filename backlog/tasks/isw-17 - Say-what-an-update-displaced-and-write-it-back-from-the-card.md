---
id: ISW-17
title: Say what an update displaced and write it back from the card
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-27T22:54:18Z'
updated_date: '2026-12-28T20:53:24Z'
field_updated_at:
  content: '2026-12-28T20:09:13.262Z'
  status: '2026-12-28T20:53:24.525Z'
  assignee: '2026-12-28T20:53:24.525Z'
labels:
  - phase-3
  - US3
milestone: 001-boot-menu
dependencies:
  - ISW-16
  - ISW-15
  - ISW-10
references:
  - specs/001-boot-menu/spec.md
  - specs/001-boot-menu/plan.md
documentation:
  - doc-1
ordinal: 17000
workflow_history:
  - at: '2026-12-27T22:54:20Z'
    status: To Do
  - at: '2026-12-28T20:53:24Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
menu/: when the layout changed, name the displaced firmware and offer to write it from its copy in /inkswitch/ on the card into the slot the updated firmware left. Without a copy, name the installer command (FR-014, decision-2).
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 In the emulator, after a simulated update the menu names the displaced firmware and restores it from the card
- [ ] #2 Without a copy it names the command and writes nothing
- [ ] #3 On a reader, after a real update of the hosted firmware both start again, written down
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From the review of ISW-15: after a rollback, the slot that the updated firmware left is in use again by its old version. The restore must know that case and not write over it.

From ISW-15: the record holds the name of the displaced firmware, and layout_changed says that there is one. This task clears both after the firmware is back or the owner gives it up. Until then the menu names it at each opening.

From ISW-35: add writes no copy to the card, because a reader in download mode does not reach it, and nothing reads such a copy yet. So this task also decides how a copy gets into /inkswitch/, under which name, and who writes it, such as the owner on a computer. Until then the way back for a firmware that was written over is add again, from the computer.

From the review of PR 30: a firmware with a version rule in profiles/firmwares.txt whose text is not found has its whole image read at each opening of the menu. If that is too slow on a reader, let the rule say how far to look.

From ISW-47, before the menu of a release gets the code for the card:
- It fits only with CONFIG_COMPILER_OPTIMIZATION_ASSERTIONS_SILENT, for the whole menu app. A failed assert on a reader then stops the program without a text that says which one. The maintainer should know that before it is chosen.
- A question for the maintainer: does exFAT need a licence from Microsoft here? And do the cards that are sold with this reader come with exFAT? Cards above 32 GB usually do, so with FAT alone the menu may refuse the cards of many owners. Neither was looked up yet.

Also from the review of ISW-47: decide whether the menu checks the chip's revisions itself before it erases a slot. Neither the installer nor ISW-47 does, and here the old image is gone when the loader refuses the new one. The menu can read the chip's fuses. And say in what state the card's power (GPIO 5) is left at a start and at a sleep.
On exFAT: FatFs's application note (elm-chan.org/fsw/ff/doc/appnote.html, read on 2026-12-28) calls exFAT a patent of Microsoft, and says that a commercial product may need a licence, depending on where it goes.
<!-- SECTION:NOTES:END -->
