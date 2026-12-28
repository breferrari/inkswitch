---
id: ISW-35
title: Make the installer add a firmware
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-28T10:52:15Z'
updated_date: '2026-12-28T23:17:57Z'
field_updated_at:
  status: '2026-12-28T23:17:57.146Z'
  assignee: '2026-12-28T13:15:32.718Z'
  content: '2026-12-28T23:17:57.146Z'
labels:
  - phase-4
  - US2
milestone: 001-boot-menu
dependencies:
  - ISW-20
decisions:
  - decision-11
ordinal: 33000
workflow_history:
  - at: '2026-12-28T10:52:17Z'
    status: To Do
  - at: '2026-12-28T13:15:32Z'
    from: To Do
    status: In Progress
  - at: '2026-12-28T13:55:10Z'
    from: In Progress
    status: To verify
    checked: {ac: [1, 3]}
  - at: '2026-12-28T23:17:57Z'
    from: To verify
    status: Done
    checked: {ac: [2]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
installer/core and installer/cli: 'add', as the contract has it. It makes a full backup, and writes a released image into the slot that is not chosen, with a name for it (FR-013). The copy on the card is for ISW-17. Split from ISW-20, which installs.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 A test shows no esptool write command is issued without a checked backup and a yes
- [x] #2 On a reader, after add both firmwares are in the boot menu, and the one that was there starts with its books and settings
- [x] #3 In the emulator, each cut between two steps of add leaves a firmware that starts
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
The command: inkswitch add <image> --backup <new file> [--name <name>] [--slot <1|2>]. It is behind the feature 'install' (decision-10).

It makes a full backup of its own first, as remove does, because the firmware that is in the slot now is only in there afterwards. The contract asks for a backup that exists already: it changes with this.

Before the yes:
1. check has no reason to refuse, and inkswitch is whole on the reader.
2. The image is one: for this chip, exactly as long as the file, with bytes that fit its own hash and an app description, and not longer than the slot. That refuses a merged file that begins at 0, a loader, and a damaged download, each with words of its own. inkswitch's own menu app is refused too. Nothing in the image is changed (FR-007).
3. The slot is the one that is not chosen, or the one that --slot names. The other one has to hold a whole firmware, and no update may be on trial.
4. A name, suggested as install does it. The same name as the other firmware's is refused, because the menu would show two alike.
5. The question says what goes into which slot, which firmware is overwritten, if there is one, and that it is then only in the new backup.

The list:
a. Only if --slot names the chosen slot: otadata, then the record, name the other one.
b. The image into the slot. The other slot is compared right before it, because nothing else starts from here on.
c. The record, with the new name and hash. An overwritten firmware that the menu still names is forgotten if it is the one that came back.
What was chosen stays chosen. The loader, the table, nvs, the card and the other slot are not touched (FR-013).

A damaged record is written new, with the other firmware's own name. One of a later version refuses the command.

What add and remove share in the command (their own backup, a second run that goes on from it, the note beside it) moves to one file.

The copy on the card: a reader in download mode does not reach its card, and nothing reads such a copy yet. It moves to ISW-17, which builds the reading, so that both sides agree on its name and place.

Tests first, as for remove: the list for each slot, each cut, a second run, each refusal, the emulator after each step, and chip.py. Two released images are tried in the emulator from their downloads, and none is committed.

Criterion 2 needs a try on the maintainer's reader. So the task ends in To verify.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
What to try on the reader, with a yes for the run, and after the tries of ISW-20 and ISW-38:
1. inkswitch check. inkswitch has to be whole.
2. inkswitch add <released image> --backup <new file>, in a build with --features install. Read the question, then type yes.
3. The reader restarts into the boot menu. Both firmwares are listed with name and version. The one from before starts, with its books and settings. After a Reset the new one starts too.
4. Start the first one again: are its settings and its network still there after the other one ran? Both use the same nvs.
Write down what was seen, and the firmwares with their versions.

Evidence, 2026-12-28: the command's tests see no write before the backup and the yes, for criterion 1. tests/emulator/add.py for criterion 3. docs/proofs/add-in-the-emulator.md has the numbers, and two released firmwares.

Open until the maintainer answers, and the merge waits for it: add makes its own backup in place of taking one, and the copy on the card moves to ISW-17. The description of this task still names the copy.

Answered by the maintainer on 2026-12-28: yes to both, decision-11.

For the try on a reader, 2026-12-28: the maintainer may take CrossInk 2.1.0, firmware-x4-pro-v2.1.0.bin, 5,870,176 bytes, which fits. By its source it uses /.crosspoint on the card, as CrossPoint does, so it may change that one's settings and reading progress. inkswitch's backup does not hold the card. Copy the card before the try.

On the maintainer's reader on 2026-12-29, with CrossInk 2.1.0: docs/proofs/two-firmwares-on-a-reader.md. The CrossPoint that was there opened its book with its settings.
<!-- SECTION:NOTES:END -->
