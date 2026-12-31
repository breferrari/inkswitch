---
id: ISW-127
title: Ask once, with one click
status: To Do
assignee: []
created_date: '2026-12-31T11:56:38Z'
updated_date: '2026-12-31T11:56:42Z'
field_updated_at:
  content: '2026-12-31T11:56:42.279Z'
labels:
  - US3
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
decisions:
  - decision-28
ordinal: 111000
workflow_history:
  - at: '2026-12-31T11:56:40Z'
    status: To Do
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
<!-- AC:END -->
