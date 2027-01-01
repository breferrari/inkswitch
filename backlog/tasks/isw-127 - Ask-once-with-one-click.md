---
id: ISW-127
title: Ask once, with one click
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-31T11:56:38Z'
updated_date: '2027-01-01T16:49:40Z'
field_updated_at:
  status: '2027-01-01T16:49:40.585Z'
  assignee: '2026-12-31T17:09:44.403Z'
  content: '2027-01-01T15:01:05.847Z'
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
  - at: '2027-01-01T15:01:05Z'
    checked: {ac: [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]}
  - at: '2027-01-01T16:49:40Z'
    from: In Progress
    status: Done
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/page/setting.js, web/page/setup.js and web/reader/gate.js. Names, what changes and the yes are on one screen. The button names the act, such as Replace A with B. The whole list is folded away. decision-28 and FR-008 have the rule.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 One click on the button that names the act begins the work, and nothing is typed
- [x] #2 The gate opens once, for the list that was shown, as before
- [x] #3 The screen says that the books stay, what is removed, and that a backup comes first
- [x] #4 The end says how to open the boot menu another time
- [x] #5 The box of the current step fills in three patterns by its own progress. A finished one turns to the page colour for a moment and then is solid with a check mark in pixels, at once for who asks for less motion
- [x] #6 Everything that changes lists what is on the reader, what is written and what stays, and is folded
- [x] #7 Below the bar is a list of the steps of this run, as in the draft: a backup unless it is skipped, each firmware that is fetched, the write, the check
- [x] #8 The list above the button says to keep the cable in, and what may happen else
- [x] #9 Reset and Power are marked on the drawn reader at the end
- [x] #10 A cut before the first write says that nothing was written. A later one offers Put it back as it was. Continue beside it is in ISW-98
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
All page tests pass in Chromium. The set-up, the page and the restore pass on the emulated chip (P11). Each screen was compared with the mock, dark at 1280 and light at 390. The screens differ from it only where Continue is missing after a cut, until ISW-98, and where firmwares are fetched, until ISW-124. On 2027-01-01 the maintainer said yes to these changes of the mock: the boot menu and the settings in the whole list, the sentence about the read-only mark only where it is so, and a line for a firmware that may not keep to the mark. The spec lost what the page no longer says.
<!-- SECTION:NOTES:END -->
