---
updated_date: '2026-12-29T09:50:20Z'
id: decision-14
title: Skip the image check at a wake from deep sleep
date: '2026-12-29T09:50:11Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The loader read the whole image at each start, a wake included, and the maintainer found the wake slow. From ISW-54
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
A wake starts a slot that was checked at an earlier start without reading its whole image again. Every other start checks the whole image, and so does a wake when the loader's note of the check is lost.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
An image that is damaged while the reader sleeps runs until the next restart, which checks it. The time saved is not measured on a reader yet. Going to sleep does not change, because the loader does not run then.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Check at each wake: it costs the time again each time. ESP-IDF's own setting for this: it keeps its note in RTC memory that a hosted firmware may use, and goes past the loader's order of slots.
<!-- SECTION:ALTERNATIVES:END -->

