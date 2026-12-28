---
id: ISW-34
title: Find the case with keys that failed once
status: To Do
assignee: []
created_date: '2026-12-28T10:36:39Z'
labels: []
dependencies: []
ordinal: 32000
workflow_history:
  - at: '2026-12-28T10:36:41Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
On 2026-12-28 one run of tests/emulator/keys.py passed 23 of 24 cases. Which one failed was not kept, because only the end of the output was looked at. It ran beside run.py and the installer's tests, which were being compiled. Nine full runs after it were clean, four of them at the same time. Until this is found: keep the whole output of keys.py, and not its end.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A case that fails leaves its name and its whole log in a file, without an option
- [ ] #2 The cause is found and fixed, or 50 runs beside a compiler are clean and the task says so
<!-- AC:END -->
