---
updated_date: '2026-12-28T13:55:46Z'
id: decision-11
title: Let add make its own backup, and leave the copy on the card to the menu's task
date: '2026-12-28T13:55:45Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The contract had add take a backup that exists, and write a copy of the image to the card. From ISW-35
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
add makes a full backup of the reader into a new file each time, as remove does. It writes nothing to the card. ISW-17 decides how a copy gets there, and builds what reads it
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The firmware that is written over is always in a backup. Each run takes some minutes longer. Until ISW-17 is built, a firmware that was written over comes back only from a computer
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
An earlier backup: it may not have the firmware as it is now. The copy by add: a reader in download mode does not reach its card, and nothing reads such a copy yet
<!-- SECTION:ALTERNATIVES:END -->

