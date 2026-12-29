---
updated_date: '2026-12-29T10:26:27Z'
id: decision-17
title: Read exFAT cards in the boot menu
date: '2026-12-29T10:25:57Z'
status: accepted
source_question: ISW-17#q3
answer_promotion: 712966b5-985d-477c-820e-d7754a0e0184
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Cards above 32 GB usually come with exFAT. From ISW-17
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The menu app reads exFAT beside FAT16 and FAT32, with FatFs.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
FatFs's own note says that a commercial product may need a licence from Microsoft. Look at this again before inkswitch is part of something that is sold.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
FAT32 alone, and the menu says so: most large cards would have to be formatted first.
<!-- SECTION:ALTERNATIVES:END -->

