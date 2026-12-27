---
updated_date: '2026-12-27T23:29:58Z'
id: decision-5
title: Overwrite the record of a later version when a choice has to be written
date: '2026-12-27T23:29:31Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From ISW-12. The record has two sectors, and a write goes to the one that does not hold the newest valid record. If parts of two versions of inkswitch are on one reader, a sector can hold a record in a later format. FR-005 says that a choice MUST last until the next choice, so a write cannot be refused.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
A sector with a later version counts like an empty one for the next write. Its fields are never read. If both sectors hold a later version, the write goes to the first one.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
A write never puts our only readable record at risk, and there is always a sector to write to. The later version's record is lost. A later version of inkswitch then meets a record in our format, so it must be able to read it.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Never overwrite a later version: then a write goes to the sector with our only record, where a cut loses it, or it is refused, which goes against FR-005.
<!-- SECTION:ALTERNATIVES:END -->

