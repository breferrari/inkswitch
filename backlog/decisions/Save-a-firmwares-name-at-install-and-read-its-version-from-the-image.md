---
updated_date: '2026-12-28T08:35:31Z'
id: decision-6
title: Save a firmware's name at install and read its version from the image
date: '2026-12-28T08:35:08Z'
status: accepted
source_question: ISW-16#q1
answer_promotion: dff30593-28ca-4c9e-a4c2-a70aae4a190c
---
## Context

<!-- SECTION:CONTEXT:BEGIN -->
From ISW-16, question 1. Many released images carry the name of the library they were built with, not their own, so the boot menu would show two equal lines. FR-003 asked for a name and a version read from the image. The maintainer chose on 2026-12-28.
<!-- SECTION:CONTEXT:END -->

## Decision

<!-- SECTION:DECISION:BEGIN -->
The installer suggests a name and the owner can change it. It is saved in the record, and it always wins. The version is read from the image, in the menu app and only when the image is a new one. A data file in profiles/ says where known firmwares keep it, picked by the recorded name. If no version is found, the name is shown alone.
<!-- SECTION:DECISION:END -->

## Consequences

<!-- SECTION:CONSEQUENCES:BEGIN -->
The version stays right after a firmware updates itself, and a fork is not shown under its parent's name. The data file needs an entry for each firmware, and care when one changes. If it turns out to need one for each release, the version comes from the app description alone. When one firmware installs an image of another, the name is wrong until it is given again.
<!-- SECTION:CONSEQUENCES:END -->

## Alternatives

<!-- SECTION:ALTERNATIVES:BEGIN -->
Save name and version at install: simplest, but the version is wrong after the first own update, against story 3. Read both from the image: nothing to type, but a fork can have its parent's name and an unknown firmware has none.
<!-- SECTION:ALTERNATIVES:END -->

