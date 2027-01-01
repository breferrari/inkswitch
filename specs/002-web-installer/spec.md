# Feature Specification: Web installer

**Feature Branch**: `isw-23`

**Created**: 2026-12-29

**Status**: Approved by the maintainer on 2026-12-29. FR-020 and FR-027 changed after that and were approved with the plan. More changed on 2026-12-31. See [below](#changed-after-the-approval)

**Input**: A page of inkswitch's own. The owner picks the brand and the model of the reader, sees what is in its flash, and chooses a firmware for each of the two slots: CrossPoint, its nightly, CrossInk, the reader's stock firmware, another one, or what is there already. It works for one new firmware beside the old one, and for two new ones on a reader that still has its stock firmware.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See the reader and save it (Priority: P1)

The owner picks brand and model, connects the reader, and sees its flash as a table: both slots with the firmware in each, and the small parts beside them. The page can read the whole flash, keep it as a backup, and check what it kept.

**Why this priority**: Everything else rests on it, and it writes nothing to the flash.

**Independent Test**: On an emulated reader, in Chromium and in Firefox: the table is right, and the kept backup equals the flash.

**Acceptance Scenarios**:

1. **Given** a supported model was picked, **When** the reader is connected, **Then** the page shows each part of the flash with its size, and for each slot the firmware's name and version, or that it is empty or not known.
2. **Given** another chip or another table than the picked model has, **When** the reader is connected, **Then** the page stops and says what does not fit.
3. **Given** a model that inkswitch does not support yet, **When** the owner picks it, **Then** the page draws it, says why it does not work yet, and connects to nothing.
4. **Given** the owner did not skip the backup, **When** the browser cannot keep it, or what it kept does not equal the flash, **Then** nothing is written.

---

### User Story 2 - The way back (Priority: P2)

The owner gives the page a backup of this reader and gets the reader back as it was then. It is also meant for a reader that does not start any more, as far as its USB port still answers.

**Why this priority**: Principle II: the way back is tried before a write is offered. So it is built before story 3.

**Independent Test**: Install with the command line, damage the loader, restore on the page, and compare the flash with the backup.

**Acceptance Scenarios**:

1. **Given** a backup made by the page or by the command line, **When** the owner restores it with either of the two, **Then** the flash equals the backup.
2. **Given** a file that is damaged or from another reader, **When** the owner picks it, **Then** the page refuses it before any write.

---

### User Story 3 - Choose what is in each slot (Priority: P3)

For each slot the owner chooses: keep what is there, one of the known firmwares for this model, the firmware from their own backup, or a file of their own. The page shows the flash as it is and as it will be, and lists what changes and what goes away. After one yes it does all of it, and the reader restarts into the boot menu with both.

**Why this priority**: It is what owners come for.

**Independent Test**: On an emulated reader, each of the four cases below, from the first click until both firmwares have started.

**Acceptance Scenarios**:

1. **Given** a reader with one firmware, **When** the owner keeps it and chooses a second one, **Then** both are in the boot menu, and the first one has its settings.
2. **Given** a reader with only its stock firmware, **When** the owner chooses two others, **Then** both are in the boot menu, and the page said before the yes that the stock firmware is afterwards only in the backup.
3. **Given** a reader with inkswitch, **When** the owner replaces the firmware of one slot, **Then** the other slot is the same as before, byte for byte.
4. **Given** nothing but the names or nothing at all was changed, **When** the owner goes on, **Then** no firmware is written again.
5. **Given** a firmware that cannot go into a slot, **When** the list for that slot is shown, **Then** the firmware is in it with the reason, and cannot be chosen.
6. **Given** two firmwares, of which one may not keep to the read-only mark of the slots, **When** the whole list is opened, **Then** the page says there not to use that firmware's own update, because it may replace the other one.
7. **Given** a firmware that is in no list, **When** it is in a slot or picked as a file, **Then** it can be kept or chosen, and the page says that it was never seen under inkswitch.

---

### User Story 4 - A newer inkswitch (Priority: P4)

The reader has an older inkswitch than the page. The page says so and offers the update. Both firmwares and their settings stay.

**Why this priority**: An owner who came through the page has to be able to stay with it.

**Independent Test**: Update an older build in the emulator, and start both firmwares.

**Acceptance Scenarios**:

1. **Given** an older inkswitch, **When** the owner says yes, **Then** only the loader and the menu are replaced, after a backup.

### Edge Cases

- The cable comes off, the tab is closed, or the computer sleeps in the middle of a write.
- The page is opened again after a cut, perhaps on another computer, and knows nothing of before.
- Another program or another tab has the port open.
- The reader does not restart by itself.
- The browser cannot open a serial port, or the owner said no to its question.
- The browser has no room for the backup, or was told to clear what it kept.
- The list of releases cannot be reached.
- The same firmware is chosen for both slots.
- Two readers are connected, or the owner picks the port of something else.
- The owner made a backup, used the reader for a week, and comes back with that file. Or they pick an older backup of the same reader.
- The owner has the backup and lost the description beside it.
- The reader has a newer inkswitch than the page, because the page is old or was kept by the browser.
- The stock firmware asks for a passcode at its start. The other firmware does not, and reads the same card.

## Requirements *(mandatory)*

### Functional Requirements

**What the page may decide**

- **FR-001**: The page MUST decide by the same rules as the command line: one shared code says what is in a slot, what fits, what is refused, what is written where, in which order, and where to go on after a cut. The page MUST NOT have rules of its own for a write.
- **FR-002**: Setting up both slots in one piece of work MUST be part of those shared rules. The command line MUST offer it too.
- **FR-003**: Brands, models and known firmwares MUST be data. No logic may name one. (Principle V)

**Model and connection**

- **FR-004**: The owner MUST pick brand and model before the reader is connected. The page MUST compare the choice with all that the reader tells about itself, and stop when something does not fit. A model can have more than one known table, such as an earlier one of its maker, and each of them MUST be accepted that the command line accepts. Where a wrong choice would pass every check, the page MUST look for something on the reader that differs, such as the mark of a firmware made for the other model, and stop when it finds it. It MUST also say, where the owner connects, which model it does not work on, and where its name stands. Where nothing on the reader differs, the page rests on the choice of the owner. The X4 Pro and the X4C are such a pair.
- **FR-005**: Models without support MUST be shown as not supported yet, and MUST NOT lead to a connection.
- **FR-006**: The commands that can reach a reader MUST be a fixed list, checked at the one place through which they all go. None may write a fuse, turn on secure boot or flash encryption, or close the USB port. (Principle II)
- **FR-028**: The page MUST read the locks of the chip first, and stop before any write if one is closed or cannot be read.
- **FR-029**: A page that finds an inkswitch, a table or a record newer than it knows MUST write nothing, and say where the newer page is. (ISW-77)

**Before a write**

- **FR-007**: Before the first write the page MUST have read the whole flash, compared it with the reader's own checksum, saved it, and read what it saved again. It does so by itself after the yes. It keeps the backup in the browser and also gives it as a download, asks for no folder, and asks for no file back. It MUST say that the backup holds passwords, and let the owner delete a kept one, also without a reader. A deletion can be taken back while its row is on the screen. The owner MAY skip the backup with one checkbox, which is off at each visit. The button that begins the work then says that it goes without a backup. Outside of begun work the backup MUST equal the flash as it is now, by the reader's own checksum. If it does not, the page makes a new one. (Principle III)
- **FR-008**: The page MUST show the flash as it is and as it will be, with what changes, what goes away and what stays, and write only after a yes to it. The yes is one click on the button that begins the work. What a newcomer does not need for it is folded away. One yes covers the whole piece of work that was shown. (Principle III)
- **FR-009**: Restore on the page MUST have been tried on a real reader before the page offers any other write to the public. A write that was not tried yet MUST be left out of the normal build, as in the command line, and the page MUST show which build it is. (Principle II)
- **FR-030**: The backup is the flash and its description. The page gives both in one archive without compression, from which any tool can take them, and takes that archive or the two files. The page MUST be able to make the description again when the flash file equals what is on the connected reader. In any other case it MUST refuse the flash file alone.

**During and after a write**

- **FR-010**: Each write MUST be compared with the reader's own checksum. After a failure the page MUST stop, say what state the reader is in, and say what to do next. If nothing was written it MUST say that.
- **FR-011**: A cut MUST leave a reader that starts a whole firmware or the boot menu by itself, at each point except while the loader or the table is written. On a reader on which no firmware started before, this holds from the first new firmware that can start on, and what the page says of the cable covers the time before. Those writes MUST be as few and as short as they can be. A cut in them MUST be repaired by the page over USB, which rests on an open question below, but for another browser after a skipped backup (FR-012), and the page MUST say before the yes that this moment exists.
- **FR-012**: After a cut, a new visit with the same backup MUST be able to finish or undo the work. How far the work came MUST be read from the reader, and never from what the page remembers. In the same browser the page compares the reader with what it kept, and asks for no file. It goes on with the list of writes that it kept before the first one, and plans nothing again. Another browser can only put the backup back. After a skipped backup nothing can undo the work.
- **FR-013**: The settings that firmwares keep in the small parts of the flash MUST stay as they are. The page MUST NOT erase them. A firmware may still change what another one keeps there.
- **FR-014**: At the end the page MUST say how to restart the reader by hand, whether or not it was told to restart.

**The firmwares**

- **FR-015**: For each model the page MUST offer the known firmwares by name: at first CrossPoint, CrossPoint's nightly, CrossInk and the stock firmware. The owner MUST also be able to use a file of their own, and it goes through the same checks.
- **FR-016**: The page MUST link for a known firmware to the project that releases it. It MUST show the newest version and the one before it, and link to their files, where it may read the project's list (FR-022). It MUST offer a nightly where the project has one, with a link to the project where no list has it. The page fetches it (FR-031), or the owner downloads it and gives it to the page. Several files may be given at once, and the page MUST find out itself which is which.
- **FR-031**: The page MAY fetch a release through a relay of inkswitch's own, after the owner's yes to the work. The relay MUST pass on only files of releases of the projects that are listed for it, MUST NOT change, store or log anything, and is asked for nothing but the file of a release that the owner chose. A project is listed only if its licence allows that its file is passed on, and the page MUST show what that licence asks for, such as a link to the source. The page MUST compare the file with the checksum that it read from the project's own list, and refuse it if there is none or if it is another one. Without the relay, the owner MUST still be able to download the file and give it. The list before the yes names a release that is still to be fetched by its version, size and checksum in the project's list. The page fetches it after the backup and before the first write, and looks at it as at any other file. If it is another one or cannot go into its slot, the work ends there, and nothing was written.
- **FR-017**: Where the project publishes a checksum, the page MUST compare the file with it, and refuse another file under that name. Where there is none, the page MUST say that the file was only checked for being whole. The list MUST hold the SHA-256 of each file that was tried under inkswitch, so that the page can say whether this is that one. That is not a checksum of the project, and the page MUST NOT call it one.
- **FR-018**: inkswitch MUST NOT host, change or decrypt a firmware of another project. A relay that passes a file on unchanged, and keeps none of it, does not host it. (Principle I)
- **FR-019**: A file that holds a whole flash with a table MUST be accepted if the firmware in it can be told. Only the firmware is taken from it, unchanged by its own hash, and the page MUST say that the loader and the table in the file are not used. The stock firmware comes as such a file.
- **FR-020**: The list of known firmwares MUST hold on which model and version each was seen under inkswitch, on a reader or only in the emulator, and what its own update does. The choice of a firmware does not show it. Before the yes, the page MUST say when a chosen version was never seen under inkswitch, on a reader or in the emulator. Where a firmware may not keep to the read-only mark of the slots, its box and the whole list MUST say not to use its own update. (Principles IV and VI)
- **FR-021**: A firmware that was tried after the boot menu, or in that slot, and not seen to work MUST NOT be kept or offered there. The page MUST say so and which way there is, such as the maker's own update before inkswitch is installed.

**Privacy and access**

- **FR-022**: What is read from the reader MUST NOT leave the computer. The page MUST be held by the browser to the addresses the maintainer approved, for lists of releases and for the relay, and use no analytics. Every script it runs MUST be served with it and fixed by its hash, the serial library included.
- **FR-023**: The page MUST say that a backup is private: it can hold Wi-Fi passwords and keys of the reader.
- **FR-024**: The page MUST carry the loader and the menu app itself, built from the commit it shows. It MUST show their hashes, and they MUST equal those of the command line of that commit.
- **FR-025**: The page MUST work in the current Chrome, Edge and Firefox on a computer. In any other browser it MUST say so at once.
- **FR-026**: The page MUST be usable with the keyboard alone and with a screen reader, and tell its progress in words.
- **FR-027**: Brands and projects MAY be shown with their logo, in one ink, with the sentence that they are projects of their own and that names and logos belong to their owners. Before the page is public, each logo MUST come from its owner, and its use MUST have been checked, in one ink too. Else the name stands there as text. The name MUST be there for a screen reader in any case. What works comes first, then A to Z, for brands and for models. A model that is not supported can be picked to look at, and the page does not go on with it.

### Key Entities

- **Model**: a brand, a name, whether it is supported, and its profile if it is.
- **Known firmware**: a name, its project, where its releases are listed, which file is for which model, whether a checksum is published, and what was seen of it.
- **Choice for a slot**: keep, a known firmware, the one from the backup, or a file.
- **Backup**: as in the first feature: the flash and its description.
- **Begun work**: what a cut left behind, as the reader and the backup show it.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: An owner who has never used a command line goes from one firmware to two, and another one from the stock firmware to two others, by following the page alone.
- **SC-002**: In the emulator, in two browsers, a cut at each write of each action ends as FR-011 says.
- **SC-003**: The page and the command line write the same bytes for the same reader, files and names.
- **SC-004**: A backup on a real reader equals the one of the command line. It is meant to take less than five minutes. That number is a wish: in the emulator it took 70 to 80 seconds, and no reader was timed.
- **SC-005**: A new known firmware, or a new model whose chip and panel are supported, is added without a change to the logic.

## Assumptions

- The Xteink X4 Pro is the only supported model at first. The picker is there from the beginning.
- Without the relay (FR-031) the page needs no server of its own: it links to files, and the owner gives them to the page.
- Taking inkswitch off without a restore stays with the command line.
- One partition table for all. A table made for the chosen firmwares, which HA Paper would need for its settings, is a feature of its own (ISW-66).
- Phones and tablets are out of scope.
- The page is public only after it worked on a real reader. The emulator is enough to build and merge it. (Principle VI)

## Decided by the maintainer

On 2026-12-29 the maintainer took the first answer of 1 to 4, and decided the fifth.

1. **How a file comes to the page.** The owner downloads it and picks it. Or the page fetches it: from a project that agreed, or through a small server of inkswitch's own, which somebody has to run and answer for.
   Changed on 2026-12-31, see [below](#changed-after-the-approval).
2. **Which lists the page may read.** Only `api.github.com`, which is documented for that. CrossPoint's nightly and the stock firmware get a link without the newest version. Or also `crosspointreader.com` and `api-prod.xteink.cc`: they let other pages read, and nobody was asked.
3. **One yes for the whole piece of work** (FR-008), typed as in the command line. Or a click. Changed on 2026-12-31, see [below](#changed-after-the-approval).
4. **The command line sets up both slots at once too** (FR-002). That adds to the contract of the first feature.
5. **Where the page is served from.** GitHub Pages, at `inkswitch.brennoferrari.com`: an address of its own, because a browser gives the right to a USB port to a whole address. Building and publishing it is a kind of release, and waits for the maintainer. This is [decision-25](../../backlog/decisions/Serve-the-page-from-GitHub-Pages-at-inkswitch.brennoferrari.com.md).

## Changed after the approval

The first two on 2026-12-29, from the maintainer's comments on a clickable draft of the page. The maintainer approved them with the plan, on the same day.

- **FR-020:** where a firmware was seen working stood on each choice. It helped nobody to choose. Now the page says it before the yes, and only where something was not seen on a reader.
- **FR-027:** brands were text without logos. Now they may have one, under conditions. The order, and that a model without support cannot be picked, are new.

On 2026-12-31, after the maintainer used the page on their reader. Handling files, folders and a typed yes was in the way, and made an owner doubt.

- **FR-004:** the owner answered a question about the model. Now one line beside the button names the X4C. The page still stops at a reader whose firmware was made for another model. If nothing on the reader says so, the page rests on what the owner picked.
- **FR-007:** the backup was a chapter of its own, saved by the owner and given back. Now the page makes and keeps it by itself, and the owner may skip it.
- **FR-008:** the yes of the page was typed. Now it is a click. The command line keeps its typed yes.
- **FR-011 and FR-012:** after a cut the owner gave the files again. Now the page has them. After a skipped backup no other browser can go on.
- **FR-027:** a model without support could not be picked. Now it can, to look at it, and the page says why it does not go on.
- **FR-011, for a reader on which nothing starts:** it was refused. Now a new firmware can come, and the rule for a cut begins with the first one that can start.
- **FR-025:** another browser named the command line. Now it says where the page works, and gives the link to take along.
- **FR-030:** the backup was two files. Now the page gives one archive that holds both.
- **FR-013, FR-020 and FR-031:** before the yes, the page said what is known of settings that two firmwares share, and which version ran only in the emulator. It was also to say what the relay sees. The maintainer took these out: the [mock](mock/README.md) does not have them.
- **FR-016, FR-018, FR-022 and FR-031:** the owner downloaded each firmware. Now the page can fetch it through a relay. The relay goes online only with the maintainer's own yes.

On 2027-01-01, with the one click and with going on after a cut.

- **FR-020 and scenario 6 of story 3:** before the yes, the page said of each firmware what its own update does. The read-only mark of the slots keeps most updates away, so now only a firmware that may not keep to it is named, in its box and in the whole list.
- **FR-011:** on a reader on which nothing starts, the list said until when nothing would. The line about the cable says what the owner has to do, and the maintainer took the rest out.
- **FR-012:** on another computer the owner could finish the work by giving all files again. The mock has no screen for that. Now another browser can only put the backup back, and the one that began keeps the list itself.

## Open questions about the hardware

- Does a long read through a browser arrive whole over a real cable, on macOS, Windows and Linux? (ISW-11)
- Does a long write?
- Does the reader restart by itself when a browser asks for it, also after a write? (ISW-79)
- What can be read on an X4C that differs from an X4 Pro? What the X4 Pro's menu app does on an X4C was concluded from their pins, and nobody saw it.
- Can the page reach a reader with a damaged loader, or only after the owner pressed the buttons for the download mode?
- ~~Does the stock firmware draw after the boot menu on a real panel, as it does in the emulator?~~ It does, [from the second slot of one reader](../../docs/proofs/two-firmwares-on-a-reader.md#the-stock-firmware-in-the-second-slot). It sleeps and wakes there without the menu when its Power button is set to a short press.
- What do CrossPoint, CrossInk and the stock firmware do to what the others keep in `nvs` and `littlefs`? CrossPoint and CrossInk are [looked at](../../docs/two-firmwares-one-card.md). The stock firmware is not.
- What does the update of the stock firmware do to the other slot?
