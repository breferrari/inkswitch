---
id: ISW-69
title: Require a wake that does no needless work
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T10:00:08Z'
updated_date: '2026-12-29T10:01:29Z'
field_updated_at:
  status: '2026-12-29T10:00:31.415Z'
  assignee: '2026-12-29T10:00:29.540Z'
  content: '2026-12-29T10:01:29.091Z'
labels: []
milestone: 001-boot-menu
dependencies: []
references:
  - specs/001-boot-menu/spec.md
ordinal: 60000
workflow_history:
  - at: '2026-12-29T10:00:12Z'
    status: To Do
  - at: '2026-12-29T10:00:29Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T10:00:31Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
A reader sleeps and wakes all day, and restarts rarely. The loader checked the whole image at each wake until ISW-54, because nothing in the spec asked what a wake may cost. The maintainer asked for a rule on 2026-12-29.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The spec says that a wake goes straight back to the book, and that the loader leaves for a restart what can wait
- [x] #2 The plan names the requirement where it describes the wake
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Add FR-021 to the spec with the words the maintainer agreed to on 2026-12-29. Name it in the plan where the wake skips the check.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
FR-021 is in the spec, and the plan names it at the wake. No code changes: ISW-54 built what it asks for today.

After the review: FR-021 names the sleep of a hosted firmware, because the menu sleeps too and a wake from there opens it again. It says what does not wait. The time of a wake is measured in ISW-54; the plan gets the number then.
<!-- SECTION:NOTES:END -->
