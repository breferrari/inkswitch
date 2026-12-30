---
id: ISW-119
title: Run only the checks that a change needs
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-30T13:42:14Z'
updated_date: '2026-12-30T14:27:40Z'
field_updated_at:
  status: '2026-12-30T14:27:40.203Z'
  assignee: '2026-12-30T13:43:29.930Z'
  content: '2026-12-30T14:27:40.203Z'
labels: []
dependencies: []
ordinal: 103000
workflow_history:
  - at: '2026-12-30T13:42:16Z'
    status: To Do
  - at: '2026-12-30T13:43:29Z'
    from: To Do
    status: In Progress
    checked: {ac: [3]}
  - at: '2026-12-30T14:26:05Z'
    checked: {ac: [2]}
  - at: '2026-12-30T14:27:04Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 4]}
  - at: '2026-12-30T14:27:40Z'
    from: Done
    status: In Progress
    unchecked: {ac: [1, 4]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
Asked for by the maintainer on 2026-12-30. A change of a footer waited 20 minutes for the tests of the installer on macOS, which read nothing of it.

A push to main runs everything. In a pull request a check is skipped only when each changed file is on a list of files that this check does not read. A file that is on no list, or a failure to find out, runs everything.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 A pull request that changes only the page or texts does not wait for the tests of the installer
- [x] #2 A push to main runs every check
- [x] #3 A file on no list, a moved file and a failure to find out run everything, and a test holds the first two
- [ ] #4 The checks that main requires keep their names and still hold a merge back when one fails
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
tools/ci-skips has for each check the files that it does not read. A job at the front of ci asks it, in the version of main, about all files of the pull request. The jobs behind it run unless they were told to skip, so a failure runs everything. The installer keeps its job and leaves out its steps, because main requires the two names.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Criterion 1 and the one on the names need a pull request after this one is on main: this one changes ci.yml, which is on no list. Criterion 2 is the run on main after the merge.

The run on main at fe52b49, after the merge: every check ran, no step left out but the question itself, and all were green.

The first pull request with a task alone, #101 at dd9a6a8: all checks ended 47 s after it was opened. Loader and menu app, and web page, were left out, and the installer kept its two names with its steps left out. GitHub had it as ready to merge, so the five names that main requires count. That a check that fails still holds a merge back is by the rule of main, which was not changed, and was not tried. A change of the page alone was not seen yet.

Two halves are still open, and the task stays open for them: a pull request that changes the page alone (criterion 1), and a check that fails and holds a merge back (criterion 4). The next ones of each kind show it.
<!-- SECTION:NOTES:END -->
