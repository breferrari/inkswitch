---
updated_date: '2026-12-31T13:18:37Z'
id: decision-27
title: Let the owner skip the backup
date: '2026-12-31T11:55:23Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
Principle III asked for a full, checked backup before each first write. For somebody who writes their own builds many times a day that is too slow. The maintainer decided on 2026-12-31.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The tool makes the backup by itself. The owner may skip it, each time by their own choice. On the page that is one checkbox, which is off at each visit.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Without a backup there is no way back to what was on the reader. After a cut only the browser that began can finish. The button that begins the work says that it goes without a backup.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Use one earlier backup again and compare the rest with it: a way back stays, but it is a procedure in the way of somebody who wants none.
<!-- SECTION:ALTERNATIVES:END -->

