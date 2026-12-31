<!--
Sync Impact Report
Version: 2.0.0 -> 3.0.0
Principle III: the owner may skip the backup, each time by their own choice. Principle II: the way back to the state before a write is not promised then. The maintainer decided it on 2026-12-31
Templates checked: plan-template.md (Constitution Check reads this file), spec-template.md, overrides/tasks-template.md: no change needed
Follow-up: ISW-121 brings the same choice to the command line, and with it FR-008 of specs/001-boot-menu and its contract installer-cli.md
-->

# inkswitch Constitution

## Core Principles

### I. Firmwares as released

inkswitch MUST work with each firmware it hosts as that firmware's project releases it. It MUST NOT require a changed build of a hosted firmware, and MUST NOT ship one. A way of switching that only works with a patched firmware is not done. inkswitch MUST NOT depend on a change that only another project can make, such as a new call in a firmware or in an app runtime: what it needs from a hosted firmware is what that firmware's releases already do.

Why: a changed build has to be made again for every release of the firmware, and its users no longer run what that project tested. A feature that waits for another project's yes is not in this project's hands.

### II. The reader always comes back

Every write to a reader MUST have a way back to the state before it, and that way MUST have been tried before the write is offered to anyone. Only an owner who skips the backup (principle III) goes without the way to the state before. inkswitch MUST NOT burn an eFuse, turn on secure boot or flash encryption, or close the ROM download mode or the USB port. After any failure, a full flash over USB MUST still bring the reader back.

Why: the part inkswitch replaces is the part that starts everything else.

### III. The owner's yes, and a backup first

Nothing MUST be written to a reader without the explicit yes of the person it belongs to. Before the first write, a full backup of the reader's flash MUST exist and MUST have been checked. The owner MAY skip the backup, by their own choice each time. The tool MUST make it otherwise, and what begins the work MUST say that it goes without a backup. This binds the tools inkswitch ships, and everyone who works on it, people and agents alike.

Why: the reader holds what its owner reads, and the backup is the way back that principle II promises. Somebody who writes their own builds many times a day has that way in their builds.

### IV. Updates do not break it

A hosted firmware's own update MUST NOT silently remove the boot menu or the other firmware. Where inkswitch cannot prevent that, it MUST notice it when the boot menu opens next, say so on the screen, and offer a repair. The documentation MUST say, for each firmware, what its update does.

Why: every firmware installs into the slot it is not running from, and with two slots that is where the other firmware lives.

### V. Neutral about firmware and board

inkswitch MUST NOT name a firmware or a board in its logic. A reader is described by a profile: its chip, flash layout, buttons and display. A hosted firmware is described by what can be read from its image, and by the name its owner gave it. The Xteink X4 Pro is the first profile and not the only one.

Why: the people who want this run different firmwares, and some of them test their own.

### VI. Seen on hardware, or marked unverified

A claim about a reader counts as confirmed only after it was seen on a real one, and the record MUST say which model, which firmware and which version. Every other claim MUST be marked unverified, in specs, documents and profiles. An emulator shows how code behaves, not how a reader does.

Why: the published facts about these readers contradict each other, and a wrong one here costs a reader.

### VII. Small, and one job

The loader, the code that runs at every start, MUST do one thing: start what was chosen, or the boot menu. It MUST NOT use the network, read books, or keep settings of a hosted firmware. Installing, backing up and repairing belong to tools that run on a computer or as an app of their own, not to the code that runs at every start.

Why: code that runs before everything else has to be small enough to read in full and to trust.

## Licence and sources

inkswitch is released under the MIT licence. Code taken from another project keeps that project's licence and notice, and the pull request that brings it says where it came from.

## How work moves

[`AGENTS.md`](../../AGENTS.md) says how work moves: specs with Spec Kit, tasks in the backlog, one task to one pull request. A plan passes its Constitution Check before its tasks exist, and a task that touches a principle names it by number in its criteria.

## Governance

This constitution comes before every other document of the project. The maintainer decides it. A change needs a pull request that says what changes and why, and a new version: a new or removed principle or a changed meaning is a major version, an added rule or section a minor one, and wording a patch. A change that goes against a principle waits until the principle is changed first.

**Version**: 3.0.0 | **Ratified**: 2026-12-27 | **Last Amended**: 2026-12-31
