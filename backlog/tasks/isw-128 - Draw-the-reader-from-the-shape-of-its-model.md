---
id: ISW-128
title: Draw the reader from the shape of its model
status: To Do
assignee: []
created_date: '2026-12-31T12:10:17Z'
labels:
  - US1
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 112000
workflow_history:
  - at: '2026-12-31T12:10:19Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
In web/page/drawn-reader.js, web/style.css and the data of the models. The drawing of the reader is made by hand once, and lacks the left key and Reset. Give each supported model a shape as data: body, screen, and each key with its edge, place, length and role. The page draws it, switches it with the picked model and marks a key by its role. No model is named in web/ (principle V). Asked for by the maintainer on 2026-12-31. For the X4 Pro: Reset is on the top edge towards the right, Power on the right edge at the top, the right page key below it, the left one across from that, and Home is a touch key at the bottom. The maintainer said so, and the overview in the maker's X4 Pro user guide shows the same.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A model without a shape gets a plain outline without keys, and none that is wrong
- [ ] #2 The X4 Pro is drawn from its data with all five keys at their places
- [ ] #3 Power is marked where the page asks to wake the reader, and Reset and Power at the end
- [ ] #4 The menu in the drawing fits each shape, also on a phone
<!-- AC:END -->
