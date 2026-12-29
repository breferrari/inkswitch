---
id: decision-13
title: Allow linked code of other projects to name readers and firmwares
date: '2026-12-29T00:41:42Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Principle V says that inkswitch does not name a firmware or a board in its logic. freeink-sdk, linked by decision-12, names many readers. Asked at the merge of ISW-53.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
Unchanged code of another project that is linked in is not inkswitch's logic. Which reader of it is built is named in the profile. The maintainer decided it on 2026-12-29.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The check for names reads our own files alone.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Our own port of the drivers, which named no reader and had to follow each change by hand.
<!-- SECTION:ALTERNATIVES:END -->

