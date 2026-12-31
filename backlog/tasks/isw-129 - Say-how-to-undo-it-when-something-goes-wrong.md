---
id: ISW-129
title: Say how to undo it when something goes wrong
status: To Do
assignee: []
created_date: '2026-12-31T14:36:29Z'
updated_date: '2026-12-31T14:40:46Z'
field_updated_at:
  content: '2026-12-31T14:40:46.523Z'
labels: []
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
  - docs/install-and-ways-back.md
ordinal: 113000
workflow_history:
  - at: '2026-12-31T14:36:31Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
An owner whose reader no longer starts needs a short answer to what to do now. docs/install-and-ways-back.md has the ways back for the command line, and says that nobody has tried one without a backup. The page is for people who use no command line, and ISW-121 lets them skip the backup. So: a short list of questions and answers in docs/, in plain words and for the page first: the reader does not start, the set-up was cut off, I want it as it was, I have no backup or lost it. For the last one, find out what the full package or the installer of the reader's maker brings back over inkswitch. Rehearse it in the emulator before it is written down. A link to it on the page is a change of the agreed mock and needs the maintainer's yes first.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 Each of the four questions has an answer that needs no command line
- [ ] #2 The way back without a backup ran in the emulator over a reader with inkswitch, and the text says what it does not bring back
- [ ] #3 The text says which ways were tried on a reader and which only in the emulator
- [ ] #4 The maintainer said whether and where the page links to it, and the mock has it first
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The answers are for every reader that inkswitch supports. What differs between models, such as the buttons and the maker's own reinstall, is told for each model.
<!-- SECTION:NOTES:END -->
