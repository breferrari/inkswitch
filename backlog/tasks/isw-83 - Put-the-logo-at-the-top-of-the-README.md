---
id: ISW-83
title: Put the logo at the top of the README
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:07:31Z'
updated_date: '2026-12-29T22:07:34Z'
field_updated_at:
  status: '2026-12-29T22:07:34.694Z'
  content: '2026-12-29T22:07:34.694Z'
labels: []
dependencies: []
references:
  - README.md
ordinal: 70000
workflow_history:
  - at: '2026-12-29T22:07:33Z'
    status: In Progress
  - at: '2026-12-29T22:07:34Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked for by the maintainer: the mark and the name in the boot menu's pixel letters, as the web installer's draft has them.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The README begins with the logo, and it can be read in GitHub's light and dark theme
- [x] #2 The title is still a heading, with the name for a screen reader
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Two SVG files drawn from the glyphs in menu/main/screen/font.h. Looked at on the backgrounds of both themes.
<!-- SECTION:NOTES:END -->
