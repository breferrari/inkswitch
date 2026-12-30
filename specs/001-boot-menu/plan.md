# Implementation Plan: Boot menu

**Branch**: `isw-2` | **Date**: 2026-12-27 | **Spec**: [spec.md](./spec.md)

## Summary

Three parts. The loader, a replaced second-stage bootloader, reads why the chip started and which slot was chosen, and starts a firmware or the menu app. A small menu app in a partition of its own draws the list and repairs what an update displaced. An installer on a computer backs up, checks, writes and restores. Its rules are one Rust core that a web installer will use too. Hosted firmwares are written as released and keep updating themselves: an update lands where that firmware puts it, and the boot menu puts the displaced firmware back from a copy kept on the card.

The facts are in [research.md](./research.md) (bootloader, layout, buttons) and [research-installer.md](./research-installer.md) (tools, locked readers, emulators). Nothing in them was tried on a reader. So the first phase proves the facts the design stands on, and the build starts only after it.

## Technical Context

**Language/Version**: C on ESP-IDF v5.5.x for the bootloader and the menu app. Rust (stable) for the installer.

**Primary Dependencies**: ESP-IDF's bootloader support code, through its documented override of the bootloader's `main` component. The installer's rules are a Rust crate without access to hardware, which also compiles to WebAssembly. Under it an adapter moves the bytes: for the command line, esptool 5.7 or later, run as a separate program and not bundled, because it is GPL and inkswitch is MIT ([decision-4](../../backlog/decisions/Put-the-installers-logic-in-one-Rust-core-under-the-command-line-and-the-browser.md)).

**Storage**: the flash. One sector pair for inkswitch's own record. A folder `/inkswitch/` on the card for the kept copies of the hosted images. The backup is a file on the computer.

**Testing**: unit tests on the computer for everything that does not touch hardware: the record's format, the reading of image headers and partition tables, the installer's refusals. An emulator that starts a full 16 MB image for the bootloader and the menu app. A reader for what principle VI asks.

**Target Platform**: ESP32-S3, first profile Xteink X4 Pro (16 MB flash). The installer on macOS and Linux first, Windows when somebody can test it.

**Project Type**: firmware (two images) plus a command-line tool.

**Performance Goals**: a start without the button takes no longer than an owner notices, judged by using a reader (FR-002, SC-003). From the press in the boot menu to the other firmware's first screen: that firmware's own start time plus at most 2 s (SC-002). That one is measured on a reader and corrected here if the reader says otherwise.

**Constraints**: the bootloader fits 32 KB (0x0 to 0x8000) and uses no display, no card and no network. The menu app fits 256 KB. No eFuse is touched. The partition table sector is written by the installer only, never at a start.

**Scale/Scope**: two hosted firmwares, one reader model.

## Constitution Check

| Principle | How the plan meets it | Gate |
|---|---|---|
| I. Firmwares as released | Images are written byte for byte. Nothing needs a call from a firmware or a runtime: the way in is a button, and an update is repaired afterwards, not prevented by a changed build | Pass |
| II. The reader always comes back | No eFuse, no secure boot, no encryption. Phase 1 proves the restore before any other write is built. The bootloader region is written once at install, never at a start | Pass, on proof P1 |
| III. Yes and backup first | The installer cannot reach a write without a checked backup and a yes. Work on the maintainer's reader follows the same rule, task by task | Pass |
| IV. Updates do not break it | An update succeeds as the firmware intends. The bootloader sees that the layout changed, the boot menu says so and puts the displaced firmware back from its kept copy, or names the installer command | Pass, on proofs P3 and P4 |
| V. Neutral | A profile file per reader. What the logic knows of a firmware comes from its image: chip, size, hash, version. Its name is a label the owner gave, and where a known firmware keeps its version is data in `profiles/`. No name in the logic | Pass |
| VI. Seen on hardware | Every fact from the research is a proof task with a written result before something is built on it | Pass |
| VII. Small, one job | The bootloader chooses and starts. Drawing, the card and repair are in the menu app, which runs only when asked or when something is wrong. Install and backup are on the computer | Pass |

## The design

### Flash layout the installer writes (X4 Pro profile)

| Name | Type | Offset | Size | Holds |
|---|---|---|---|---|
| (bootloader) | | 0x0 | 0x8000 | inkswitch's bootloader |
| (table) | | 0x8000 | 0x1000 | this table |
| nvs | data | 0x9000 | 0x5000 | as shipped |
| otadata | data | 0xE000 | 0x2000 | as shipped |
| app0 | ota_0 | 0x10000 | 0x7A0000 | a hosted firmware |
| app1 | ota_1 | 0x7B0000 | 0x7A0000 | a hosted firmware |
| menu | factory | 0xF50000 | 0x7E000 | the menu app |
| iswrec | data, custom | 0xFCE000 | 0x2000 | inkswitch's record, two sectors |
| littlefs | data | 0xFD0000 | 0x14000 | as shipped, not moved |
| coredump | data | 0xFE4000 | 0x1C000 | as shipped, not moved |

The two slots lose 256 KB each. A hosted image of up to 7,995,392 bytes fits. The largest image for the X4 Pro in [the research](research.md) has 6.79 MB, so about 1.2 MB are left over it. More room for the menu is taken from that. Whether a hosted firmware minds the smaller slots and the two new partitions is proof P2.

Until 2026-12-28 the menu had 0x3E000 bytes at 0xF90000, and the slots 0x7C0000 each. A reader with that table is not moved to this one. `check` says that another build is on it, and `install`, `add`, `update` and `remove` write nothing to it. Its owner restores the backup from before that install, and installs again. The loader and the menu app take every offset from the table on the reader.

The split into a bootloader and a menu app is [decision-1](../../backlog/decisions/Choose-in-a-replaced-bootloader-and-draw-in-a-menu-app-of-its-own.md).

### What happens at a start

1. The bootloader reads the reset reason and otadata.
2. A wake from sleep, or a restart by the running software: it starts the slot that otadata names. This is every normal start, and also how the menu app starts what was chosen.
3. A power-on, or a reset from outside: it starts the menu app.
4. The chosen slot crashed three times in a row, each time within 60 seconds of its start: it starts the menu app.

The bootloader neither reads nor writes the record: that is the menu app's. ESP-IDF's part of it writes otadata, and only for an update on trial.

**How crashes are counted.** A hosted firmware cannot tell us that it started well. But ESP-IDF's panic handler leaves a note in a register before it restarts the chip, and a watchdog is a reset reason of its own. The count, the slot, the time of the start and the bit for a wake are in `RTC_CNTL_STORE0`, a register that ESP-IDF v5.5.5 calls reserved and does not use. So nothing is written to the flash. A restart that was wanted, a wake, a reset by hand, another slot and a later crash each begin a new count. A wake from the menu's own sleep does not, if the menu had opened because of the crashes: it opens again. The 60 seconds go by the nominal rate of the chip's internal slow clock. If a firmware switches that clock to a 32 kHz crystal, they become about four minutes, and later crashes count too.

Not counted: a firmware that hangs without a reset, and one that hangs before it has stopped the RTC watchdog of the bootloader, because that reset clears the register too. The Reset button opens the menu in both cases.

**If a firmware uses the register itself,** it keeps its value. The bootloader writes the register only while it holds 0, as after a power-on, or a word with the bootloader's mark. While it holds anything else, crashes are not counted, and do not open the menu. That lasts until the RTC domain is reset, as by a power-on, also if the value is a stray one. Two cases remain:

- One value in 256 begins with the mark by chance. It is overwritten, and may be read as a count: at worst the menu opens after one crash.
- A 0 that a firmware wrote cannot be told from an unused register, and is overwritten.

A code search of the default branches of arduino-esp32, freeink-sdk and CrossPoint on 2026-12-28 found no use of it. Such a search does not see other branches or prebuilt libraries.

**Updates on trial.** The bootloader has ESP-IDF's rollback turned on: an update that does not say that it works is undone at the next start. Some hosted firmwares rely on that. The loader of the X4 Pro seems to have it too, which is concluded from comparing builds and is unverified. Four rules follow:

- When the menu app starts first, the bootloader only reads otadata. ESP-IDF's function would note that the update had its try.
- Without a key, the menu app starts what the loader goes back to, and says that an update did not say it works and which firmware starts instead. If the other slot cannot start, or none is named, it asks for a choice. If the owner chooses the update, it gets its trial once more. Once it is undone, choosing its slot accepts it for good, without a trial.
- An update that was undone while the menu was not open is told at its next opening, once. The menu app writes the record for that, and never otadata: that one it writes only for a choice of the owner.
- The menu app is built without the option, or every choice of the owner would be on trial.

**An update** is noticed by the menu app, when it opens: a slot holds an image that the record does not know. The update itself goes on without the menu, as that firmware intends. A wake and a restart go past the menu too, so it can be weeks until the owner learns of it (FR-014). If the firmware that was in the slot is in neither slot now, the record keeps its name.

**A wake does not read the whole image again** (FR-021). ESP-IDF reads and hashes an image from end to end before it starts it, some MB at each start. The loader leaves that out at a wake from deep sleep, if it checked the image of the slot that otadata names at an earlier start, and that slot was the last one started. One bit in the word of the crash count says so. The header and the segments are looked at all the same, so a slot that was erased is refused. If that fails, the whole check and the order above follow.

Every other start checks the whole image: the first one of a slot, a restart, a crash, a start from the menu. An update on trial never gets the bit, and a reset by hand takes it away, because a computer may have written to the reader. While a firmware keeps a value of its own in the register, each wake checks the whole image too. That case does not meet FR-021: the loader then has no place for its note, and cannot know that the image was checked.

What is given up: bytes that change inside an image while the reader sleeps are not noticed at the wake. If the firmware then crashes, the next start checks the whole image, and the menu says that it does not start. If it does not crash, it runs on until its next restart.

ESP-IDF's own way, `CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP`, is left out: it goes past the order above, and keeps its note in RTC memory that a firmware may use.

### What the menu app does

Lists the slots by the name in the record and the version read from the image, and marks the chosen one. On a choice it writes otadata, then the record, and restarts. The loader goes by otadata, so a cut between the two starts what was chosen, and the menu marks that as used last. When the layout changed, it says which firmware was displaced, and offers to write it back from `/inkswitch/<name>.bin` on the card into the slot the updated firmware left. Without a copy on the card it names the installer command. It never writes the bootloader or the table.

Writing back goes in this order: the file is checked whole, by the rule that the installer has for a firmware; the blocks that it needs are erased; all but its first 4 KB are written, read back and compared; the first 4 KB, with the image's header, come last. So a slot that is not whole has no header, and is empty for the menu and the loader. A cut in the last write leaves a header over a wrong hash or checksum, which the loader does not start. The menu app cannot write the card: the code for it is left out. It reads FAT16, FAT32 and exFAT.

This is built and was tried in the emulator ([P4](../../docs/proofs/p4-write-back.md)), but only a build for tests has it. When the menu offers it, and what it says, is ISW-17.

### Where a name and a version come from

Many released images carry the name of the library they were built with in their app description, not their own ([the test data](../../common/testdata/README.md) has one). So the name is given at install: the installer suggests one, from the app description unless that names a known library builder, or from the data file, and the owner can change it.

The version is read from the image. A data file in `profiles/` says for a known firmware which text comes before its version. The rule is picked by the recorded name, so a fork gets its parent's rule only if the owner named it so. Without a rule, the app description's version counts, unless that names a library builder. If nothing is found, the menu shows the name alone. A firmware without an entry is a normal case, not a fault.

The menu app looks for the version, never the loader, and only when the hash an image carries differs from the one in the record. When the image in a slot is a new one, the firmware that ran before wrote it, so it gets that firmware's name, unless its hash is one the record knows. That is wrong when one firmware installs an image of another: then the name is given again with the installer.

This is [decision-6](../../backlog/decisions/Save-a-firmwares-name-at-install-and-read-its-version-from-the-image.md).

### How inkswitch is removed

`install` saves the original loader and table in a small file, the originals: the flash from 0 to the end of the table, 36 KB on the X4 Pro, where nvs begins. The bytes stay as they were read. On the one reader seen, the hash in the shipped loader does not fit its bytes, because the header's flash frequency was changed without a new hash, and the reader starts with exactly that.

`remove` goes in this order:

1. A full backup, made now and checked.
2. otadata, then the record, name the kept slot, if they do not yet.
3. If the kept firmware is in the second slot, a copy of it to the first, compared. The second is named and whole until then.
4. otadata, then the record, name the first slot.
5. The first sector of the second slot is cleared, at its place in our table and at its place as shipped. What is left there would look like a firmware, to a loader or to a later `install`. The first slot is compared before this, because nothing else starts from here on.
6. The original table, then the original loader, each compared. Our loader starts the first slot under the shipped table too. The shipped loader under our table was never seen.
7. The menu app and the record are cleared.

A step that would change nothing is left out. A second run finds its place by comparing the reader with the backup of step 1. The record does not count for that, because the menu may have written it since.

otadata and the record each have two sectors, and a write goes to the one that does not count, so a cut leaves the old entry. If only otadata was written, the loader starts what it names, and that slot is whole.

Steps 2 to 6 rest on a fact of the profile: the first slot and otadata begin at the same offsets in the original table and in ours. They do on the X4 Pro, 0x10000 and 0xE000. `remove` refuses a profile where they do not.

So between any two steps one firmware starts, if the loader starts what otadata names when it finds no menu partition. That is a rule for the loader. A cut inside step 6 can leave a reader that does not start: a second run in download mode finishes it, and `restore` with the backup of step 1 undoes it. Each cut point is tried in the emulator, with each slot kept and each slot chosen before, and the whole on a reader, before `remove` is offered.

`install` has the same problem the other way round. The second slot begins at 0x7F0000 as shipped and at 0x7B0000 in the table above, so a firmware in it has to move. The two places overlap. [The order of an install](#the-order-of-an-install) deals with that.

This is [decision-7](../../backlog/decisions/Remove-inkswitch-with-the-original-loader-and-table-saved-at-install.md).

### The order of an install

`installer/core` makes the list, and nothing else decides what is written. Every byte comes from the checked backup or from our build, never from the reader, so the list can be run again after a cut.

1. The originals are saved. This writes nothing to the reader.
2. **One firmware, in the second slot:** it is written to the first slot. Its old place stays whole until otadata names the new one. So a single firmware always ends in the first slot.
3. otadata names the first slot, unless it does already. That includes an otadata with no valid entry: with our table, such a start opens the menu, and nothing starts by itself.
4. **Two firmwares:** the second is written to its new place, which runs through the start of its old one. From here until step 6 only the first firmware can start. The first slot is compared with the backup once more before this step.
5. The menu app, then the record, which names the first slot. Both lie in the end of the shipped second slot.
6. The loader, then the table. With two different firmwares it has the mark on both slots. In between, our loader meets the shipped table and starts what otadata names, as it does while inkswitch is removed.
7. **If the second firmware was the one that starts:** otadata, then the record, name the second slot.

A write of otadata goes to the sector that does not count, with the next sequence that names the slot, computed from the backup.

**After a cut between two steps,** or inside any step but 6, a firmware starts. That was seen in the emulator, with the place of a write erased, half written and written. A real flash chip can leave a sector half erased, so a reader has to confirm it. With two firmwares it can be the one that was not chosen. **A cut inside step 6** leaves a reader that does not start: download mode and the backup bring it back. The question before the yes says both.

**The run after a cut** takes the same backup. The core compares the reader with what each step leaves, and goes on at the step that was cut. If the reader is neither as the backup has it nor as a cut leaves it, somebody wrote to it since, and nothing is written. nvs, littlefs and coredump are not compared, because a firmware may have changed them. A new backup made after a cut is refused, if it has our loader, our table, or an app at the new place of the second slot: it would hold the damage.

**Refused too:** no whole firmware, a firmware longer than a new slot, an update that has not said yet that it works. A firmware whose bytes do not fit its own hash is not kept. ESP-IDF's loader does not start such an image. Whether the shipped loader does is unverified, so the question before the yes names it, and says that it may be overwritten and stays in the backup. The owner decides.

**What was shown, and with which loader.** [`install.py`](../../tests/emulator/install.py) starts the flash after each step and after cuts inside it. ESP-IDF's own loader stands for the shipped one, which is only in a private backup. So steps 2 to 5 are shown under a loader of that kind, and not under the shipped one. That is for a try on a reader (ISW-20). [`chip.py`](../../tests/emulator/chip.py) runs the command itself, through the real esptool, against an emulated chip in download mode.

### How a firmware is added

`add` makes a full backup first, as `remove` does: the firmware that is written over is only in there afterwards. Then it goes in this order:

1. Only if the owner named the chosen slot: otadata, then the record, name the other one.
2. The image, into the slot that nothing names. The other slot is compared right before this, because nothing else starts from here on.
3. The record, with the new name and the image's hash. One write for both of its sectors: the menu app may have written the record after a cut, and then its own could be the later one.

4. The table with the mark on both slots, only if it is not there yet.

What was chosen stays chosen. So after a cut in steps 1 to 3 the other firmware starts, and the same command goes on from its backup. After a cut in step 4 no firmware starts, and the same command mends it over USB. Between 2 and 3 the menu app takes the new image for an update, and gives it the name of the firmware that ran. Step 3 puts that right. Once an addition is done, its backup is not taken for another one: it does not have what came to the reader since.

A record that says which firmware an update had written over is cleared of that, because both slots now hold what the owner put there. A damaged record is written new, with the name that the other firmware has itself.

[`add.py`](../../tests/emulator/add.py) starts the flash after each step and after cuts inside it.

### How inkswitch itself is updated

`update` makes a full backup first. Then it writes the menu app, and the loader last. The order is the point: while there is no whole menu app, the loader that is there starts the firmware that otadata names, and only while the loader is written does nothing start. A part that is the build's already is not written.

Between the two writes the earlier loader is there with the new menu app. They share otadata, and the word in the register that counts crashes. The menu app asks that word only whether there were too many crashes. What the earlier loader left there is not trusted: esptool's reset at the end is a start by hand, and there the new loader clears the bit that says an image was checked. Whoever changes what they share has to keep such a pair starting, in both orders.

If two different firmwares are there from before the mark, the table with the mark comes after the loader. A cut there needs USB, and the same command goes on.

Nothing else is written, so a run that goes on compares only the loader, the table and the menu app's partition with the backup. The owner may read in between. A damaged loader or menu app under our table is no reason to refuse: a cut leaves that, and the backup from before it may be lost.

A build whose table is another one is not brought by this. The way is `restore` of the backup from before the install, and a new install.

[`update.py`](../../tests/emulator/update.py) starts the flash after each write, after cuts inside the menu app, and with both mixed pairs. [`chip.py`](../../tests/emulator/chip.py) also cuts inside the loader and the table.

### Why updates are handled this way

No fixed table lets two firmwares update themselves side by side: each installs into the next OTA slot of the one table, and that is the other firmware. So the table marks both slots as read-only once two different firmwares are there, ESP-IDF from 5.2 on refuses the write, and `add` brings the new version. That is [decision-26](../../backlog/decisions/Mark-both-slots-as-read-only-once-two-firmwares-are-on-the-reader.md), which replaces decision-2. [The guide](../../docs/updates.md) says which firmware keeps to the mark. The other ways are in [research.md](./research.md), question 3: a table rewritten at each switch needs three slots and a write to the table sector at a start, and a second slot too small for any image makes every hosted update fail. One firmware in two versions is not marked, because its next update takes only its own older version.

### When the boot menu opens

After a full power cycle and after a reset from outside, such as the Reset button or the installer. On the X4 Pro the Reset button turns the reader off, and Power then opens the menu ([seen on one reader](../../docs/proofs/two-firmwares-on-a-reader.md)). The installer ends with the reset by the chip's watchdog, which reached the loader there as a reset over USB. Where it arrives as the watchdog's own, the loader starts the chosen firmware instead of the menu, and counts no crash, because that reset clears the count. That is what the code does, not what was decided here, and it was not seen on a reader: ISW-79 has it as an open point. Never after a wake: who reads a book gets back to the book. A restart that the firmware makes itself does not open it either. There is no setting. The maintainer decided this on 2026-12-28.

The bootloader tells these apart by the reset reason, so this way in needs no button timing. Proof P5 confirms what each of them reports on a reader. ESP-IDF gives a brownout the same number as a power-on in one of its two forms, so a nearly empty battery can open the boot menu.

If what should start does not, the next in the list does:

| Start | First | Then | Last |
|---|---|---|---|
| Wake or restart | the slot otadata names | the menu app | the other slot |
| Power-on or reset | the menu app | the slot otadata names | the other slot |

So the other firmware never starts in place of the chosen one while the menu app works, and a reader with one good image starts something. Without a menu app in the table, as while inkswitch is removed, the loader does what ESP-IDF does. The menu app starts the chosen slot after 30 seconds without a key, and after 5 minutes if a key was pressed and then no other. If that slot did not start, or there is none, it says so, waits 5 minutes and sleeps until Power is pressed. Both times are defines in `isw_menu.h`.

Before anything starts, the menu app waits until all keys are up, so that the firmware does not take the press for its own, and takes the high voltage off the panel.

### How a firmware is put back

This is built behind a switch of the build, `ISW_PUT_BACK`, and is off in the menu app of a release until it was tried on a reader.

- The menu has a third row, "Put <name> back", if the record says that an update overwrote a firmware, no update is on trial, the file is on the card, and nothing else would be lost: the slot to write is not the one that starts, and is empty, damaged, or has the firmware that updated itself. The card is looked at only then. The row is never marked at the opening, and never starts by itself.
- Power on the row reads and checks the whole file, and its header against the revisions of the chip and of its fuses. Then the menu asks, with the version in the file, whether it is the one that was overwritten, and what it takes the place of. It compares the hash that it has just checked over the whole file with the one in the record. Another file is not refused: it may be a newer version. If the record or the file has no hash, the menu says that it cannot tell. Power again is the yes. A question that could not be drawn has no yes.
- It erases, writes and compares all but the first 4 KB. Then it writes the name, the version and the hash into the record, and then the first 4 KB. A cut before the last write leaves a slot that is not whole, and the row is offered again. A cut after it leaves a whole firmware with its own name.
- When the slot was seen to be whole, the record no longer says that something is missing. `otadata` stays.
- Without a file, the menu names the one that it looked for, and `inkswitch add`. The menu cannot tell where a file came from: it is as trustworthy as what can write to the card.

### How the menu app draws

The X4 Pro is sold with one of three panel controllers: SSD1677, UC8179 or UC8279. The menu app asks the panel, which writes nothing to it, and pulses its reset line afterwards. The two UC parts answer with an id. The SSD1677 does not know the question, so it is taken from the silence. With an answer that is not known, the menu app draws nothing, ignores the keys and starts the chosen slot after 30 seconds. The drawing is done by freeink-sdk, linked at one commit in `menu/freeink`. It waits for a UC panel without a limit, so it runs in a task of its own: if a picture takes longer than 15 seconds, the menu app draws no more. If that was the first picture, it takes no keys, as without a panel. If a picture was there before, the keys go on, so that the owner can still leave a firmware that is broken. The SDK keeps readings of a panel's voltage in `nvs`, which belongs to the firmwares. The menu app leaves that out and uses the value that the driver has without them. All three panels draw the same picture in the emulator, the SSD1677 on another model there. None was tried on a reader with this code. The one before it, a port of the same drivers, was tried on one reader, with one of the three.

A gesture that opens the boot menu at a wake is a convenience on top, and not settled by reading. Left is a boot strap and enters download mode when held through a reset. Right with Power is taken by a hosted firmware's own recovery. Power is the wake pin. The candidates are Power held past a set time, and Right alone. Proof P5 tries them, and the profile then names one, or none.

### The installer

`inkswitch backup`, `check`, `install`, `add`, `update`, `restore`, `remove`. [contracts/installer-cli.md](./contracts/installer-cli.md) has each. It reads in pieces and compares the file's hash with the chip's own MD5. It refuses a reader it cannot read the security state of, one that is not in a profile, and any write without a checked backup.

## Phases

| Phase | What | Ends when |
|---|---|---|
| 1. Proofs on a reader | P1 a full read and a restore with a current esptool. P2 a released firmware starts and updates under a self-built bootloader and the new table. P3 what each update path of the hosted firmware writes. P4 an image written back from the card starts. P5 which button can be read at a wake and at a cold start, and what it costs in time. P6 the loader and two apps start in an emulator. P7 a full read of the flash in a browser, for the web installer | Each has a written result. A failed proof changes this plan before anything is built on it |
| 2. Bootloader | Record format, selection, failed-start count, the button from the profile | Stories 1 and 4 pass with two firmwares placed by hand |
| 3. Menu app | List, choose, timeout, the layout-changed screen, write back from the card | Story 1 in full, story 3 |
| 4. Installer | backup, check, install, add, update, restore, remove, the refusals | Stories 2 and 5 |
| 5. Documentation | README from zero, what each firmware's update does, what was seen on which reader | SC-001 |

The web installer is the next feature, with its task on the board from the start. It is a second front end on `installer/core`, with an adapter on esptool-js, and builds on what P7 found.

## Project Structure

```text
bootloader/            ESP-IDF project: the override of the bootloader's main component
menu/               ESP-IDF project: the menu app
common/                the record's format and the image-header reader, shared by both, with tests that run on a computer
installer/core/        the installer's rules in Rust: no hardware, builds for a computer and for WebAssembly
installer/cli/         the command line, and the adapter that runs esptool
profiles/              one folder per reader model
docs/                  what was seen on which reader, and how each firmware updates
specs/001-boot-menu/
```

**Structure Decision**: two firmware projects and one tool, with what they share in `common/`, so that the record's format has one definition in C. The installer reads the same format in Rust, and both are checked against one set of test data in `common/testdata/`.

## Risks

- **P2 fails.** A released firmware does not start under a self-built bootloader. Then the design has no base, and the plan goes back to the maintainer.
- **A hosted firmware's install from a computer replaces the bootloader and the table.** That removes inkswitch. The documentation says so, and `inkswitch check` detects it.
- **Both firmwares share nvs and the card.** One may write what the other reads wrongly. Out of scope in the spec, and noted in the documentation for each pair that was tried.
- **The displaced firmware has no copy on the card.** Then only the installer brings it back. `add` writes no copy: a reader in download mode does not reach its card. The owner puts the file on the card, as `/inkswitch/<name>.bin`: the firmware's name in small letters and digits, with one dash for each run of anything else, so "HA Paper" is `ha-paper.bin`.

- **Writing the originals back is not proven.** If a cut between two steps leaves a reader that does not start, and neither the order nor the loader can close it, `remove` asks for the full backup from the install instead, and FR-015 goes back to the maintainer.

## Complexity Tracking

| Addition | Why it is needed | Simpler way rejected because |
|---|---|---|
| A menu app beside the bootloader | The bootloader has 32 KB and no display driver | Drawing in the bootloader does not fit, and would break principle VII |
| An own record beside otadata | otadata is written by hosted firmwares, so it cannot say what the owner chose or what was installed where | With otadata alone an update cannot be told from a choice |
