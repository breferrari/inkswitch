---
id: ISW-117
title: Put a first page online that says what is coming
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-30T12:56:25Z'
updated_date: '2026-12-30T12:58:30Z'
field_updated_at:
  status: '2026-12-30T12:57:05.609Z'
  assignee: '2026-12-30T12:57:05.609Z'
  content: '2026-12-30T12:58:30.561Z'
labels:
  - phase-7
milestone: 002-web-installer
dependencies: []
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 101000
workflow_history:
  - at: '2026-12-30T12:56:27Z'
    status: To Do
  - at: '2026-12-30T12:57:05Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T12:58:30Z'
    checked: {ac: [1, 2, 3, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked for by the maintainer on 2026-12-30: something to see on their site before the installer is ready. A page of plain files from the parts of web/: the drawn reader with the menu to try, what inkswitch is, that the installer is coming, and the way to the command line.

It is served at brennoferrari.com/inkswitch, where GitHub Pages puts a page of this repository, because the maintainer's own site is there already. It needs no DNS entry. It asks for no port, so decision-25 on the address of the installer stays as it is.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The page shows the drawn reader with the menu, says that the installer is coming, and links to the command line
- [x] #2 It asks no other place for anything, and asks for no port
- [x] #3 No model and no firmware is named in web/ (principle V)
- [x] #4 A workflow that is started by hand puts it online
- [ ] #5 The page opens over https at brennoferrari.com/inkswitch, and the rest of that site is as before
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. web/soon: index.html and a small script that draws the reader of web/page. web/soon.mjs puts the folder together with the style, the fonts and the names from profiles/.
2. The logo in the size that is whole on each screen, as on the branch of ISW-96.
3. publish.yml: started by hand on main, builds this page alone and gives it to GitHub Pages. ISW-116 lets it publish the tested page instead.
4. Tests in web/test/soon.test.mjs. The address is brennoferrari.com/inkswitch until the DNS entry of inkswitch.brennoferrari.com is there. All its links are relative, so it works at both.
<!-- SECTION:PLAN:END -->
