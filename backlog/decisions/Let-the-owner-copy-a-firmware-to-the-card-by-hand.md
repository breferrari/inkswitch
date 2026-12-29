---
updated_date: '2026-12-29T10:26:21Z'
id: decision-15
title: Let the owner copy a firmware to the card by hand
date: '2026-12-29T10:25:43Z'
status: accepted
source_question: ISW-17#q1
answer_promotion: d8c0c32d-858e-4745-b45d-6b22f5b9c0b2
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
The menu can put a firmware back only from a copy on the card, and something has to bring it there. From ISW-17
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The owner copies the released image to /inkswitch/<name>.bin on the card. The menu names the file.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
Whoever has no copy uses add on a computer. The installer never touches the card.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
An app or a website that prepares the card: more to build, and the installer cannot reach the card of the reader.
<!-- SECTION:ALTERNATIVES:END -->

