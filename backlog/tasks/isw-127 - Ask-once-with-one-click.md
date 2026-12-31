---
id: ISW-127
title: Ask once, with one click
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:56:38Z'
updated_date: '2026-12-31T17:09:44Z'
field_updated_at:
  content: '2026-12-31T13:36:43.992Z'
  status: '2026-12-31T17:09:44.403Z'
  assignee: '2026-12-31T17:09:44.403Z'
labels:
  - US3
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
  - specs/002-web-installer/mock/README.md
documentation:
  - doc-2
decisions:
  - decision-28
ordinal: 111000
workflow_history:
  - at: '2026-12-31T11:56:40Z'
    status: To Do
  - at: '2026-12-31T17:09:44Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/page/setting.js, web/page/setup.js and web/reader/gate.js. Names, what changes and the yes are on one screen. The button names the act, such as Replace A with B. The whole list is folded away. decision-28 and FR-008 have the rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One click on the button that names the act begins the work, and nothing is typed
- [ ] #2 The gate opens once, for the list that was shown, as before
- [ ] #3 The screen says that the books stay, what is removed, and that a backup comes first
- [ ] #4 The end says how to open the boot menu another time
- [ ] #5 The box of the current step fills in three patterns by its own progress. A finished one turns to the page colour for a moment and then is solid with a check mark in pixels, at once for who asks for less motion
- [ ] #6 Everything that changes lists what is on the reader, what is written and what stays, and is folded
- [ ] #7 A cut before the first write says that nothing was written. A later one offers Continue, and Put it back as it was where there is a backup (ISW-98)
- [ ] #8 Below the bar is a list of the steps of this run, as in the draft: a backup unless it is skipped, each firmware that is fetched, the write, the check
- [ ] #9 The list above the button says to keep the cable in, and what may happen else
- [ ] #10 Reset and Power are marked on the drawn reader at the end
<!-- AC:END -->
