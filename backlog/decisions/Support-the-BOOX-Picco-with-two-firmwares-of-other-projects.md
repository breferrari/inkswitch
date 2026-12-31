---
updated_date: '2026-12-31T16:01:21Z'
id: decision-30
title: Support the BOOX Picco with two firmwares of other projects
date: '2026-12-31T16:00:59Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The maker's firmware 1.4.0 has 12,237,168 bytes and fits beside no other one. The maker publishes full packages that bring its loader, table, recovery app and firmware back. From ISW-130, docs/research/2026-12-31-boox-picco.md
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
On the Picco the boot menu is for firmwares of other projects. The maker's own is no choice for a slot. The way back to it is a restore to the state as sold, from the owner's backup or from the maker's full package.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Whoever wants the maker's firmware has it alone, without inkswitch. The maker's package empties the settings and does not bring back spiffs and coredump: only the backup does. inkswitch does not host the package. When this is built is open, and so is what a first try on a Picco needs.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
No support for the Picco, because its own firmware cannot stay. Or an older version of the maker's firmware beside a small one, which holds only until it is updated.
<!-- SECTION:ALTERNATIVES:END -->

