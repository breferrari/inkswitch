---
id: ISW-71
title: Refuse a stale build in the emulator's scripts
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-29T10:42:20Z'
updated_date: '2026-12-29T13:37:49Z'
field_updated_at:
  status: '2026-12-29T13:35:22.325Z'
  assignee: '2026-12-29T13:17:35.422Z'
  content: '2026-12-29T13:37:49.916Z'
labels: []
milestone: 001-boot-menu
dependencies: []
ordinal: 62000
workflow_history:
  - at: '2026-12-29T10:42:22Z'
    status: To Do
  - at: '2026-12-29T13:17:35Z'
    from: To Do
    status: In Progress
  - at: '2026-12-29T13:35:22Z'
    from: In Progress
    status: Done
    checked: {ac: [1, 2, 3]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
The emulator's scripts take whatever is in the build folders. On 2026-12-29 the two test apps came from another worktree and were older than the tree. Three cases failed, which showed it. Had they passed, nothing would have told. ESP-IDF refuses to build in a folder that was configured for another tree, and leaves the old files there.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 Before its first case, each script compares what each image was built from with the sources of this tree, and stops with the command that builds it anew
- [x] #2 It says which commit or sum of sources it ran on
- [x] #3 A test copies a build from another tree and sees the refusal
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. tests/emulator/flash.py, need(): for each image that a script uses, two questions. Does the build folder belong to this tree: CMAKE_HOME_DIRECTORY in its CMakeCache.txt. ESP-IDF refuses to build in a folder of another tree and leaves the old files. And is a source of the image newer than the image: the tracked files of the folders it is built from, with the submodule. git gives a file that it changes a new time, so another branch shows too.
2. On a no the script stops before its first case, names the image and why, and prints the command that builds it.
3. Each script prints one line first: the commit, whether the tree has changes that are not committed, and a short SHA-256 of each image it uses.
4. tests/emulator/flash.test.py, without an emulator, so CI can run it: a folder of another tree, a source that is newer, a folder without CMakeCache.txt, and a good one.
No loader, menu or installer code changes.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The build folder names its own sources, so no list is kept by hand. A source of the same time as the image counts as newer. Not covered: the installer, because the scripts build it with cargo each time; a source that was changed and got an old time back. Seen on 2026-12-29 with real builds: a touched source, a menu that was not built, and a build folder copied from another worktree were refused.

After the review: the partition table is compared with its own file, and a new file in a folder that a CMake file takes whole, as common/src, is seen. A file that is embedded, firmwares.txt, is in the build's own list. No linker script is ours. The version of ESP-IDF has to be the tag that CI uses, exactly: one with changes is refused. The plan says tracked files and flash.test.py, and it became the build folder's own list and built_test.py.
<!-- SECTION:NOTES:END -->
