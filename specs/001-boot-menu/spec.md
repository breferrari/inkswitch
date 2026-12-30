# Feature Specification: Boot menu

**Feature Branch**: `isw-2`
**Created**: 2026-12-27
**Status**: Approved
**Input**: Keep a reader firmware and a second firmware on one Xteink X4 Pro, choose between them when the reader starts, with both firmwares as their projects release them, and survive their updates.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Choose a firmware at start (Priority: P1)

A reader holds two firmwares. Its owner wakes it as always and is back where they were, as fast as before. After a full power cycle or a reset, a small screen lists what is installed, with the one used last selected, and they pick one. From then on the reader wakes into that one, until they choose again.

**Why this priority**: This is the whole point. Everything else exists to make this safe.

**Independent Test**: On a reader prepared by hand with two firmwares, wake it ten times and reset it ten times, and switch in both directions.

**Acceptance Scenarios**:

1. **Given** two installed firmwares, **When** the reader wakes from sleep, or the firmware restarts it, **Then** the firmware chosen last runs, and the owner sees no boot menu.
2. **Given** two installed firmwares, **When** the owner turns the power off and on, or resets the reader, **Then** the boot menu lists both by name and version, with the one chosen last selected.
3. **Given** the boot menu is open, **When** the owner picks the other firmware, **Then** that firmware starts, and it is the one that wakes from sleep.
4. **Given** the boot menu is open, **When** the owner does nothing for a set time, **Then** the firmware chosen last starts.
5. **Given** a hosted firmware puts the reader to sleep, **When** the reader wakes, **Then** the same firmware comes back, as it would without inkswitch.

---

### User Story 2 - Set it up from a computer, with a way back (Priority: P2)

The owner connects the reader to a computer and runs the installer. It reads the whole flash into a file and checks that file before it changes anything. It shows what it will write and asks. After the yes it installs the boot menu and keeps the firmware that was running. A second command puts another firmware beside it. A third restores the backup.

**Why this priority**: Without a safe way in, the boot menu is something only its author can use. Without the way back, nobody should.

**Independent Test**: On one reader: install, start both firmwares, restore, and compare the flash with the backup.

**Acceptance Scenarios**:

1. **Given** a reader with one firmware, **When** the owner runs the installer, **Then** nothing is written before a full backup exists, was read back, and the owner said yes to a list of what changes.
2. **Given** the installer finished, **When** the reader starts, **Then** the firmware that ran before runs, with its books, settings and reading positions as they were.
3. **Given** inkswitch is installed, **When** the owner adds a second firmware from a released image, **Then** both are listed in the boot menu, and the first is untouched.
4. **Given** any state inkswitch left, **When** the owner restores the backup, **Then** the flash is the same as before the installer ran, byte for byte, apart from what the reader cannot be made to return.
5. **Given** a reader whose owner cannot be shown to be safe to write to, such as one with a locked port or an unknown layout, **When** the installer runs, **Then** it stops before writing and says why.

---

### User Story 3 - An update of a firmware does not end it (Priority: P3)

The owner updates one of the firmwares the way that firmware offers: over Wi-Fi, from the card, or from its web page. Afterwards the boot menu is still there and the other firmware still starts. Where an update has removed something, the boot menu says so when it opens next, and says how to repair it.

**Why this priority**: Every firmware installs into the place it is not running from. With two places, that is where the other one lives. A boot menu that the first update breaks is a demo.

**Independent Test**: Update each hosted firmware by each way it offers, then start both.

**Acceptance Scenarios**:

1. **Given** two firmwares, **When** one updates itself, **Then** the other still starts and is the version it was.
2. **Given** an update that inkswitch could not keep from overwriting something, **When** the boot menu opens next, after a power cycle or a reset, **Then** it names what is missing, and offers what can be done on the reader, or names the command to run on a computer.
3. **Given** a firmware updated itself, **When** the boot menu lists it, **Then** it shows the new version, or the name alone if none is found in the image.

---

### User Story 4 - Try a build without touching the one you read on (Priority: P4)

Somebody who tests firmware builds puts a test build in the second place, starts it, tries it, and goes back to their daily firmware with a reset and the boot menu. They replace the test build as often as they like. Their daily firmware, its settings and their books are never part of it.

**Why this priority**: It is a second use of the same mechanism, and it comes nearly free once stories 1 and 2 hold.

**Independent Test**: Replace the second firmware five times in a row with different builds, and start the first one in between each time.

**Acceptance Scenarios**:

1. **Given** two firmwares, **When** the owner replaces the second with another image, **Then** the first is the same, byte for byte.
2. **Given** a test build that does not start, **When** the reader is reset, **Then** the boot menu still opens and the daily firmware can be chosen.

---

### User Story 5 - Take it off again (Priority: P5)

The owner decides they do not want it. One command puts the reader back to a single firmware of their choice with the layout that firmware's project ships, and the boot menu is gone.

**Why this priority**: A tool for the part of a reader that starts everything has to be removable without the backup too, because the backup is old by then.

**Independent Test**: Install, use for a while, remove, and update the remaining firmware by its own means.

**Acceptance Scenarios**:

1. **Given** inkswitch is installed, **When** the owner removes it and names a firmware to keep, **Then** the reader starts that firmware, and that firmware's own update works as on a reader that never had inkswitch.

### Edge Cases

- The chosen firmware does not start, or crashes before it shows anything: the reader must not loop for ever. After a set number of failed starts the boot menu opens by itself.
- The boot menu button is one a hosted firmware also uses at start, such as for its own recovery.
- The battery is nearly empty when the boot menu opens or while a firmware is being replaced.
- A hosted firmware changes the flash layout during its own install, as an install from a computer with that project's tools does.
- A firmware is too large for its place.
- The two firmwares share one card and one settings area, and one of them writes something the other reads wrongly.
- The reader is locked by its maker, so that it cannot be written over USB.
- The installer is interrupted between two writes.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: A wake from sleep MUST start the firmware chosen last, without showing the boot menu. So MUST a restart that the firmware makes itself, such as after its own update.
- **FR-002**: The added time to start a firmware MUST be small enough that an owner does not notice it. The maintainer judges that by using a reader, and no measurement is needed.
- **FR-021**: A wake from the sleep of a hosted firmware MUST go straight back to that firmware, unless FR-003 or FR-006 opens the boot menu. The loader MUST NOT do work there that can wait for a restart. What decides which firmware starts, and whether it can start, does not wait. A reader sleeps and wakes all day, and restarts rarely.
- **FR-003**: The boot menu MUST open after a full power cycle and after a reset from outside, and only then, unless FR-006 opens it or its gesture is held at a wake, if the reader's profile has one. There is no setting for this. If nobody chooses, the firmware chosen last starts after a set time. It MUST list each installed firmware by the name saved when it was installed and the version read from its image. The installer suggests the name, and the owner can change it. Where no version is found in the image, the boot menu MUST show the name alone, and never the version of an earlier image.
- **FR-004**: The boot menu MUST work with the reader's buttons alone. Touch is not required.
- **FR-005**: A choice MUST last until the next choice, across starts, sleeps and losses of power.
- **FR-006**: The boot menu MUST open by itself when the chosen firmware failed to start three times in a row, or when something it expects is missing. A start failed if the firmware crashed within 60 seconds of it. A firmware that hangs without a restart is not noticed: the Reset button opens the boot menu then.
- **FR-007**: A hosted firmware MUST run as its project released it. inkswitch MUST NOT change an image it installs. (Principle I)
- **FR-019**: Nothing in this feature MUST need a change in a hosted firmware or in an app runtime. A power cycle or a reset is the way into the boot menu, and a request from inside a running firmware is out of scope. (Principle I)
- **FR-008**: The installer MUST make and check a full backup before the first write, and MUST refuse to write without it. (Principle III)
- **FR-009**: The installer MUST show what it will change and wait for a yes. A flag for use in scripts may give that yes, and nothing else may.
- **FR-010**: The installer MUST refuse a reader it does not know, or whose state it cannot read, before writing. (Principles II and V)
- **FR-011**: A restore MUST bring the flash back to the backup. What the reader cannot be made to return, if anything, MUST be named in the documentation, with how it was found.
- **FR-012**: inkswitch MUST NOT burn an eFuse, enable secure boot or flash encryption, or close the download mode. (Principle II)
- **FR-013**: The second firmware MUST be replaceable without a write to the first, to its settings, or to the card.
- **FR-014**: After an update of a hosted firmware by that firmware's own means, both firmwares MUST still start. Where that cannot be guaranteed for one way of updating, inkswitch MUST detect the damage when the boot menu opens next and say what to do, and the documentation MUST name that way. With two different firmwares on the reader, both slots MUST be marked as read-only, so that a firmware's own update is refused, and `add` brings the new version. One firmware that is there in two versions by its own update goes on updating itself. (Principle IV)
- **FR-015**: The reader MUST be removable from inkswitch to one firmware and that firmware's own layout, without the full backup from the install. For that, the installer MUST save the original loader and partition table, byte for byte as they were read, in a small file of their own. A removal MUST name the firmware that goes, and the owner says which one stays. It makes a full backup of its own first (FR-008).
- **FR-020**: Neither an install nor a removal that is cut off between two writes, or while a firmware is being moved, may leave a reader on which no firmware starts. A cut inside the write of the loader or the table can, and the installer MUST then say how to finish or undo it over USB. (Principle II)
- **FR-016**: The code that runs at every start MUST NOT use the network or the card, and MUST NOT write to the flash unless the owner chose something or a failed start is being counted. (Principle VII)
- **FR-017**: A reader model MUST be described by a profile, and no model or firmware MUST be named in the logic. The Xteink X4 Pro is the first profile. (Principle V)
- **FR-018**: Each claim about a reader or a firmware in the documentation MUST say on which model, firmware and version it was seen, or be marked unverified. (Principle VI)

### Key Entities

- **Reader profile**: one model. Its chip, flash size, layout as shipped, the button that opens the boot menu, and what is needed to draw on its screen.
- **Place**: a part of the flash that holds one firmware. It has a size and a state: empty, holds a firmware that starts, holds something that does not.
- **Hosted firmware**: what is in a place. The name saved when it was installed, the version read from its image, and its size.
- **Choice**: which place starts next, and how often it failed in a row.
- **Backup**: the whole flash in a file, with a checksum and what it was read from.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: On an X4 Pro, an owner who has never seen inkswitch goes from one firmware to two, with a checked backup, by following the README alone.
- **SC-002**: Switching takes one reset and two presses, and the other firmware is on screen within the time the plan sets.
- **SC-003**: A wake is not noticeably slower than without inkswitch, as the maintainer judges it by using a reader.
- **SC-004**: Twenty switches in a row leave both firmwares, their settings and the card as they were.
- **SC-005**: After each way of updating that each hosted firmware offers, both firmwares start, or the boot menu says what is missing. There is no way that leaves a reader that only a USB flash brings back.
- **SC-006**: A restore gives a flash equal to the backup.
- **SC-007**: A second reader model can be added with a profile and without a change to the logic. Shown by review until a second model is at hand.

## Assumptions

- The first hosted pair is CrossPoint and one other firmware built for the X4 Pro. Which other one is not part of this feature.
- The owner has a computer for the installer. Installing from the reader alone is out of scope here.
- More than two firmwares are out of scope here. The X4 Pro's two places as shipped fill its flash.
- The two firmwares share the card. inkswitch does not keep their files apart.
- A reader its maker locked against USB writes is out of scope, and the installer refuses it.

## Open questions about the hardware

Unverified, each to be seen on a reader by a task of its own. None is a question for the maintainer.

- Does CrossPoint as released start under a replaced first stage, on an X4 Pro, and does its own update still work there?
- Does any firmware cut the power when it is turned off with the Power button? By its source, CrossPoint goes into deep sleep there ([research](./research.md), question 5). Then turning it on again is a wake, and the way into the boot menu is the Reset button.
- Can a button be read early enough at a start, and at a wake from sleep, without slowing the start?
- What does each way of updating each firmware write, and where?
- Does a firmware whose install from a computer replaces the flash layout leave anything of inkswitch?
- Answered on one reader, 2026-12-28: a read that ends at the last byte of the flash works with esptool 5.7.0. The refusal of 2026-12-27 came from esptool 4.4. See [the proof](../../docs/proofs/p1-read-restore.md).
