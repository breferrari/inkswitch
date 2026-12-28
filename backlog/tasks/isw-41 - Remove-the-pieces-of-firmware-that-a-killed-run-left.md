---
id: ISW-41
title: Remove the pieces of firmware that a killed run left
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-28T13:24:33Z'
updated_date: '2026-12-28T14:40:24Z'
field_updated_at:
  status: '2026-12-28T14:39:02.859Z'
  assignee: '2026-12-28T14:39:02.859Z'
  content: '2026-12-28T14:40:24.234Z'
labels:
  - phase-4
milestone: 001-boot-menu
dependencies:
  - ISW-40
ordinal: 37000
workflow_history:
  - at: '2026-12-28T13:24:35Z'
    status: To Do
  - at: '2026-12-28T14:39:02Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
esptool gets pieces of firmware as files in a folder of the program, in the computer's temporary folder. It is removed at the end, but not when the program is killed. A released image holds nothing of its owner. One that the owner built can hold a network's password or a key, such as those of ESPHome. From inkslate's review of ISW-40, which took the backup out of there. mind's view in the same review: code that deletes folders is a risk of its own, so it has to be the narrowest that works.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 At its start a run removes the files that a killed run left, by the names that this program gives, and then the empty folder. Never a whole tree
- [ ] #2 A folder of a run that still goes on, a link, and a folder of somebody else stay
- [ ] #3 The README no longer asks the owner to delete them
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
Taken: the other way, from mind's review of PR 29, with a lock. No code looks through the temporary folder.

What esptool gets as a file today:
- check, backup, and the first look of each other command: at most the table's sector, otadata, headers, versions and hashes. No piece of a firmware's code or data. They stay in a new folder in the temporary folder, as now. restore gives esptool the backup itself.
- install, add and remove: whole firmwares, and up to 1 MB at a time read back. These are the pieces this task is about.

1. cli/src/pieces.rs, one job: the folder for the files that esptool gets. Pieces::temporary() as now. Pieces::beside(backup) is '<backup>.pieces' beside the backup, for the owner only.
2. install, add and remove use the one beside their backup. Whoever finds it there finds the backup next to it, which holds more. If the folder cannot be made, the command refuses before it asks the reader anything.
3. A file named lock in it is locked for as long as the run lives. The system frees it, also after a kill. If another run has the lock, the command refuses and touches nothing.
4. With the lock, a run first removes what a killed run left: only plain files whose names this program gives, '<hex>.piece' and '<hex>.read'. Anything else stays, and then the folder does too. A '<backup>.pieces' that is a link or a file is refused.
5. At the end the same names go, then the lock, then the empty folder with remove_dir. remove_dir_all goes from the program.
6. Each file is made new, with rights for the owner only, so a link that somebody put there is not followed.

Tests first: a run after a killed one leaves nothing; a folder whose lock is held is untouched and the command refuses before esptool starts; a link, a file, and a stranger's file inside stay; no piece of install, add or remove lies in the temporary folder; nothing is left after success, after a refusal and after a stop. Planted faults for each. chip.py for the parts that cut a run.

What it does not do: if a run is killed and nobody runs a command with that backup again, the pieces stay beside the backup. They are in a folder that says what it belongs to. The README says so in one sentence, in place of the request to delete folders.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
Another way, from mind's review of PR 29, to look at before the sweep is built: keep the pieces beside the backup, in a folder of this program's name with rights for the owner only. Every byte of a piece that comes from the reader is in that backup already, so one that stays there after a kill tells nobody more than the file next to it, and the next run writes over it by name. Only pieces of the build's own loader and menu app would stay in the temporary folder, and those are public. If something stands against it, such as a backup on a slow or read-only card, say so here and build the sweep.

From mind's review of the plan, all taken:
- A '<backup>.pieces' that is there as a link, with another owner or with wider rights is refused, never repaired.
- A second run with the same backup is refused before it looks at the reader, and is told that another run holds this backup.
- The stand-in for esptool lets a file over nvs or littlefs pass when it lies beside a backup. With the pieces there, only the backup's own file may pass, and a piece never.
- The run removes the lock file with the pieces, while it still holds the lock.
- The README names '<backup>.pieces' as the place to look after a kill, and says what still goes through the temporary folder.
<!-- SECTION:NOTES:END -->
