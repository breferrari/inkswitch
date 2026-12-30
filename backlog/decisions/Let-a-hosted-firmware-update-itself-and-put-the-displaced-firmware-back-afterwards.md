---
superseded_by: decision-26
updated_date: '2026-12-30T16:06:23Z'
id: decision-2
title: >-
  Let a hosted firmware update itself and put the displaced firmware back
  afterwards
date: '2026-12-27T22:28:28Z'
status: superseded
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From specs/001-boot-menu/research.md, question 3. Every firmware installs into the next OTA slot of the one table, which is the other firmware. No fixed table keeps two apart.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
An update lands where the firmware puts it. The bootloader notices the changed layout, and the menu app writes the displaced firmware back from a copy on the card, into the slot the updated firmware left. Without a copy it names the installer command.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Updates work as each project intends. After an update the other firmware is gone until it is put back, which rewrites one slot. A copy of each hosted image is kept on the card.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
A table rewritten at each switch, so each firmware sees its own slot and a spare: needs three slots of 5.5 MB, which current images barely fit, and a write to the table sector at a start. A second slot too small for any image: every hosted update fails, and whether it fails cleanly is untested.
<!-- SECTION:ALTERNATIVES:END -->

