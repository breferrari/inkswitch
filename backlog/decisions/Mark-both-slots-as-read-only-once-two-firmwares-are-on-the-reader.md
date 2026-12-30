---
updated_date: '2026-12-30T16:06:22Z'
id: decision-26
title: Mark both slots as read-only once two firmwares are on the reader
date: '2026-12-30T16:06:08Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Every firmware installs its update into the next OTA slot of the one table, which is the other firmware. That one was gone without a word. ESP-IDF from 5.2 on refuses to write a partition with the flag readonly. From ISW-112 and docs/research/2026-12-30-keep-one-firmware-from-the-other.md.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
With two different firmwares on the reader, the partition table marks both slots as read-only. A firmware refuses its own update then, and the owner brings the new version with inkswitch. One firmware that is there in two versions by its own update is not marked. Whether it is one goes by what the images say. If they do not say it, they are taken for two.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
No update goes over the other firmware, if the firmware keeps to the mark. An update needs a computer, or later the menu. The firmware says only that its update failed. The table is written once more on a reader that gets its second firmware, and after a cut there no firmware starts until the reader is mended over USB. Two versions of one firmware that an owner put there with another tool can still replace each other.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Let a firmware update itself and put the other one back afterwards, as in decision-2: the other one is gone until then, and it needs a copy on the card. Rewrite the table at each switch: a write to that sector at a start. Leave it and only warn: the owner reads the warning after the loss.
<!-- SECTION:ALTERNATIVES:END -->

