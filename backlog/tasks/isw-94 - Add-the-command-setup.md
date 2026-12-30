---
id: ISW-94
title: Add the command setup
status: In Progress
assignee:
  - '@breferrari'
created_date: '2026-12-29T22:09:49Z'
updated_date: '2026-12-30T05:02:37Z'
field_updated_at:
  content: '2026-12-30T05:02:37.267Z'
  status: '2026-12-30T05:02:37.267Z'
  assignee: '2026-12-30T05:02:37.267Z'
labels:
  - phase-5
  - US3
milestone: 002-web-installer
dependencies:
  - ISW-93
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 80000
workflow_history:
  - at: '2026-12-29T22:09:51Z'
    status: To Do
  - at: '2026-12-30T05:02:37Z'
    from: To Do
    status: In Progress
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/cli, by specs/002-web-installer/contracts/setup-command.md. Behind `untried` until it was tried on a reader.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 One backup and one typed yes for both slots (FR-002)
- [ ] #2 A second run with the same backup goes on after a cut
- [ ] #3 Before the yes it says what goes and is then only in the backup
- [ ] #4 chip.py runs it against the emulated chip
- [ ] #5 The documents name the command where it is offered
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
1. core/src/setup: say which slot starts if the owner names none: the one that starts now if it is kept, else the other one if that is kept, else the first.
2. cli/src/write/setup.rs with setup/words.rs, beside add and install. It reads --first and --second (keep, an app image, or a full package that core/package.rs takes the app from), the build and the names. It asks for the name of a new firmware if none was given. A kept one keeps its name, or gets the one that it calls itself.
3. The backup and the notes are those of add (write/own.rs, ending .setup), so a second run with the same file goes on. The originals are saved as by install, before the first write. What install has for that moves into a file that both use.
4. Before the yes: what each slot holds afterwards and whether it stays, moves, is copied or is new. What goes and is then only in the backup. Which one starts. What a known firmware's own update does. After which writes one would start that was not seen to work, and that the way back is then the backup over USB. That a cut in the loader or the table needs USB.
5. lib.rs: --first, --second, --first-name, --second-name, --start, for setup alone and only with untried. The usage text of untried has it.
6. Tests first: cli/tests/setup.rs against the stand-in (one backup and one yes, each of keep and file, a package, a cut and a second run, refusals before the backup where they can be known, nothing without a yes, a build without untried does not have it), the record of calls, and chip.py against the emulated chip.
Not in it: an answer to the open choices of ISW-93, anything in the default build, a try on a reader.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
From ISW-93: show the slot that gets a copy of the firmware that runs, with that word, before the yes. Leave the difference about an undone update as it is until the maintainer decided.

Also from ISW-93: 
- Say before the yes after which writes a firmware would start that was not seen to work there. The plan has them as doubtful. The way back is then the backup over USB.
- On a reader that runs from the second slot, with the first empty and both kept, the firmware moves into the first slot. Say it in words that fit somebody who chose to keep, also when they want the second slot to start.
- Do not offer the command, also not behind untried in a release, before the maintainer answered the two open choices on ISW-93.

Three things of ISW-93 wait for the maintainer, and not two: copy the firmware that runs or refuse, what an undone update means for install, and that the record names the second slot from its first write, which the code does and plan.md does not say.
<!-- SECTION:NOTES:END -->
