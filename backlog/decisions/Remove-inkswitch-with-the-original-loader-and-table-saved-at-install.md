---
updated_date: '2026-12-28T08:35:34Z'
id: decision-7
title: Remove inkswitch with the original loader and table saved at install
date: '2026-12-28T08:35:33Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From ISW-21. FR-015 promises a removal without the full backup, and the contract asked for that backup. The maintainer chose on 2026-12-28.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Install saves the original loader and partition table, byte for byte as read, in a small file on the computer. Remove makes a fresh full backup, puts the firmware the owner names into the first slot, and writes the originals back. The full backup from the install can stand in for a lost file.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
FR-015 holds, and the reader gets back the loader it came with. The order of the writes matters: each cut between two steps has to leave a firmware that starts, which is tried in the emulator and then on a reader before remove is offered. If that cannot be shown, remove asks for the full backup and FR-015 goes back to the maintainer. The profile does not need the hash of the shipped loader.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Always ask for the full backup from the install: less to build, but against FR-015, and it depends on a large private file. Write a public loader: nothing to keep, but the public one seen on 2026-12-28 is another build than the one on the reader seen, and nobody has shown that it starts there.
<!-- SECTION:ALTERNATIVES:END -->

