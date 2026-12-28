---
updated_date: '2026-12-28T09:55:40Z'
id: decision-8
title: Count three early crashes as a firmware that does not start
date: '2026-12-28T09:55:39Z'
status: accepted
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
FR-006 opens the boot menu when a firmware failed to start several times in a row, and did not say what a failed start is. From ISW-15.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
A start failed if the firmware crashed within 60 seconds of it. After three in a row the boot menu opens by itself.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Nothing is asked of a hosted firmware, and nothing is written to the flash. A firmware that hangs without a restart is not noticed: Reset opens the boot menu.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Count every start that the firmware does not confirm: an unchanged firmware cannot confirm to us, so good starts would count too.
<!-- SECTION:ALTERNATIVES:END -->

