# Implementation Plan: Web installer

**Branch**: `isw-23` | **Date**: 2026-12-29 | **Spec**: [spec.md](./spec.md)

## Summary

A page that carries the rules of the command line as WebAssembly, and talks to the reader through the browser's serial port. The rules get two new things, which the command line uses too: one list of writes that sets up both slots, and the lead through each step of a piece of work. The page draws, asks and moves bytes. It is the first thing of inkswitch that most owners see, so its design is a piece of work of its own, and comes before the page is built.

The facts are in [research.md](./research.md).

## Technical Context

**Language/Version**: Rust (stable) for the rules. JavaScript modules, HTML and CSS for the page, as browsers run them.

**Primary Dependencies**: `inkswitch-core`; wasm-bindgen for its interface to the page; `@espressif/esptool-js`, whose own ways to write are not used, only its connection, its stub and its packets.

**Storage**: the backup is two files of the owner. The page keeps nothing between visits.

**Testing**: the rules with `cargo test`. The page's guard and its logic under Node. Each piece of work against the emulated chip, under Node and in Chromium and Firefox. A reader for what principle VI asks.

**Target Platform**: current Chrome, Edge and Firefox on macOS, Windows and Linux.

**Project Type**: a static page beside the command line.

**Performance Goals**: a backup in less than five minutes on a reader. A wish, not timed yet (SC-004).

**Constraints**: one 16 MB flash and two firmwares in the page's memory. No request but to its own files and `api.github.com`. Every file it runs is fixed by a hash.

**Scale/Scope**: one supported model, 15 in the picker, four known firmwares.

## Constitution Check

| Principle | How the plan meets it | Gate |
|---|---|---|
| I. Firmwares as released | A file's own bytes are written. From a full package only the app is taken, and its own hash proves it unchanged. Nothing is decrypted or hosted | Pass |
| II. The reader always comes back | Restore on the page is built and tried on a reader before the page offers another write to the public. Until then writes are only in a build with `untried`. No command that touches a fuse, or erases the whole chip, can pass the guard | Pass, on the try of restore |
| III. Yes and backup first | The rules give no write without a checked backup that equals the reader, and a typed yes to the list | Pass |
| IV. Updates do not break it | The page says what each firmware's update does, or that it is not known. The boot menu's repair stays as it is | Pass |
| V. Neutral | Brands, models and firmwares are files in `profiles/`. A check like the one for the C code looks for their names in the page and the rules | Pass |
| VI. Seen on hardware | Each model and firmware carries what was seen, where and in which version. The page shows it | Pass |
| VII. Small, one job | The loader and the menu app are not touched | Pass |

After the design: the same. Nothing needs an exception.

## Project Structure

### Documentation (this feature)

```text
specs/002-web-installer/
├── spec.md, plan.md, research.md, data-model.md, quickstart.md
├── contracts/rules-for-the-page.md   # what the WebAssembly gives to the page
└── contracts/setup-command.md        # the command line's new command
```

### Source Code (repository root)

```text
installer/
├── core/src/
│   ├── setup.rs          # the list for both slots
│   ├── lead.rs           # one step at a time: compare, read, write, stop
│   └── package.rs        # the app out of a full package
├── cli/src/write/        # does what lead asks, with esptool
└── web/                  # a crate: the interface of core to the page
profiles/
├── models.toml           # brands and models for the picker
└── releases.toml         # known firmwares: project, list, file, what was seen
web/
├── index.html, style.css
├── page/                 # one file for each part of the screen
├── reader/               # the port: guard, read, write, restart. From tests/browser
├── releases.js           # GitHub's list, and which file is which
└── build.mjs             # puts the files together, with the loader, the menu app and the hashes
tests/browser/            # the page against the emulated chip
```

**Structure Decision**: `installer/` keeps all that decides, `web/` all that shows and moves. `web/reader/` begins as the files of ISW-11 and ISW-82.

## The design

### What the page looks like and how it speaks

This comes first of all that is built on the page, as a clickable draft with made-up readers and no port. The maintainer tries it and says yes before the real page is built.

- **One screen, and the reader's flash is the picture on it.** Two large slots that look like the boot menu's rows, the small parts as a thin line beside them. What will change is seen in the same picture, before and after.
- **It looks like the thing it is for:** paper, ink, few shades, large type, as on the reader. Dark and light. It is calm while it works for minutes.
- **One thing to do at a time.** Pick, connect, save, choose, read, yes, done. The rest is there and quiet.
- **Words of an owner,** not of a flasher: "slot" and "backup" are explained where they come first. No offsets unless asked for.
- **Refusals say what to do.** A firmware that cannot be chosen has its reason beside it.
- Keyboard, screen reader and a narrow window from the draft on, not afterwards.

### From the owner's choice to the writes

1. **Brand and model.** Data of `models.toml`. Only a model with a profile can be picked. One whose boot region must not be written is not in the picker. So its owner may pick a near one: a test gives the page the recorded table of the BOOX Picco as an X4 Pro, and it has to stop at connect and say that this is another reader.
2. **Connect.** The rules ask for the chip, the locks, the table and the slots, as `check` does. The X4 Pro and the X4C pass the same checks. So do other models with that chip, if somebody gave them the same table. Three things stand against a wrong choice:
   - A slot holds a release that was built for another model, by its checksum in the project's list. Then the page stops.
   - Something else that can be read and differs. To be looked for: the maker's device type in the flash, or the levels of the chip's pins, which are a read.
   - A question about the reader itself, not about what its firmware does with a touch. Which one, is chosen with an X4 Pro in hand. Any other answer than X4 Pro stays on this step, says why, and offers no way on. "I do not know" is an answer, and stops.
3. **Backup.** All of the flash, compared with the chip's checksum, saved, and read again from the saved file. The page has no way to send it anywhere.
   - The flash and its description stay together. A restore needs both, and for a reader that no longer equals the backup the description cannot be made again (FR-030). The page says so where it saves.
   - Where the browser has [`showDirectoryPicker`](https://developer.mozilla.org/docs/Web/API/Window/showDirectoryPicker), as Chrome and Edge do, the owner picks a folder before the read, so a refusal costs no time. The page writes both files into it, closes them, reads them back from the disk and compares. The owner gives nothing back.
   - Firefox does not have it. There both are downloads, and the owner gives them back once.
   - The bytes are compared with the chip's checksum in the page's memory. No file is made before they are equal. A file that is there already is never written over: the new one gets another name.
   - The page asks for the function and not for the browser's name. If the window fails or is closed, nothing was read, and the download is offered.
   - Only a close that came back counts as saved. Before that there is no backup. Reading the file again shows that the system has those bytes under that name, and not that they are on the disk already. A page cannot ask for more.
   - The page asks the folder for its own names, one by one, and never for a list of what lies there. It says so beside the button.
   - The port's window and the folder's window each need a click of their own.
   - The page shows the names of the files after the save, and again in the list before the yes: they are what brings the reader back, also days later.
   - To be tried: that what is read back comes from the closed file; a full disk; a folder that the browser refuses, which may be the first an owner picks, such as Documents itself, or one it may not write to; and a file of the same name.
4. **Choose.** For each slot: keep, a known firmware, the one from a backup, a file. Files are dropped at once, all together. The page knows each by its checksum, or asks which it is.
5. **The list and the yes.** The rules give the flash as it will be, what goes, what is only in the backup afterwards, and what is not known. The owner types yes.
6. **The work.** The rules lead: see below.
7. **The end.** The reader is told to restart, and the page says how to do it by hand in any case.

### The list for both slots

One rule makes the order: **something whole starts after every write but those of the loader and the table.** A firmware that is there and starts is the anchor, also when it goes in the end. A write goes to the other slot. Then what was written is the anchor, and the first slot can be replaced.

On a reader without inkswitch:

1. The first slot, if it is not the one that runs: the new firmware chosen for it is written, or, if it has none and none is chosen, the one of the second slot. That one stays there. The result shows it before the yes, as the firmware that starts now, copied. The first slot begins at the same place in both tables.
2. otadata names the first slot, if it does not yet.
3. The second slot's firmware goes to its new place: the new one, or the one that was there.
4. The menu app and the record. The loader, then the table.
5. If the first slot's firmware runs and is to be replaced: otadata and the record name the second slot, and the new one is written into the first.
6. The record, and the slot that the owner wants to start.

On a reader with inkswitch only 5 and 6 are left, beginning with the slot that is not chosen. A step that changes nothing is left out, so keeping both and changing a name writes the record alone.

- **Two new ones on a reader with the stock firmware:** the stock one stays the anchor until inkswitch and the second firmware are whole. Only then it is written over.
- **Which slot runs matters.** After an odd number of its own updates a reader runs from its second slot, and the first holds the version before. If that older one is kept, it is the anchor for a while: after a cut there it starts, with settings that a newer version wrote. The list says so before the yes, and names the version.
- **An anchor that never started on this reader** is whole by its checksum, and that is all that is known of it. This is so for a file of the owner's, and for a new firmware in the first slot. The list says from which write on the reader depends on it. A new firmware is taken as the anchor only where the one that runs has to move or go anyway.
- **An update that was undone** is no anchor and cannot be kept: otadata marks its slot as invalid or aborted. A slot that otadata never named is kept only with the word that nothing says it ever ran.
- **otadata is written without a state,** as `install` does it today (`installer/core/src/otadata.rs`): what the owner chose is not on trial, so no loader goes back from it to a slot that is half written.
- **The record never names a firmware to start that is in `not_seen_to_work`,** also not in between. If such a firmware runs in the first slot and goes, the record names the second from its first write on. otadata still names the first until the table is there, so it is the anchor.
- **Tables:** `install` takes the maker's table as in the profile, and no other. CrossPoint's own table for other models has slots of 0x640000 and a large data partition, which this list would write over. It stays refused. The maker's older table, where the small partition is called `spiffs`, is refused today too. A reader that shipped with it and updated itself keeps it, so this may be many readers. Nobody counted. The refusal says so in an owner's words. Taking that table is a task of its own, before the page goes public.
- **Between the loader and the table** our loader meets the old table and starts what otadata names. So only a cut inside one of the two needs USB, not one between them. `install.py` has that case, and the new list gets it too.
- **Refused:** a slot left empty beside a new firmware when there is no anchor, a firmware that is too long, one on trial, and what `install` and `add` refuse today.
- The writes are the ones that `install` and `add` have, and both become cases of this list. Their bytes stay the same, which their tests hold.
- Each case, with the first and with the second slot running before, is started in the emulator after each write and after cuts inside it, as [`install.py`](../../tests/emulator/install.py) does it.

This is [decision-20](../../backlog/decisions/Set-up-both-slots-with-one-list-of-writes.md).

### Who leads

The rules do. `lead` asks for one thing at a time and is told the answer: whether a range holds certain bytes, the bytes of a range, or one write. It goes on, or stops and says what state the reader is in. The command line answers through esptool, the page through its port. So neither can leave out a check.

| `lead` asks | The command line, as today | The page |
|---|---|---|
| `compare` | `esptool verify-flash` | the chip's MD5 of the range, against that of the bytes |
| `read` | `esptool read-flash` | the stub's read |
| `write` | `esptool write-flash`, which erases the sectors it fills | begin, which erases the range, and data |

The move of the command line is a pull request of its own, with nothing else in it and before anything uses it. A test writes down each call of esptool with its arguments and order, for `install`, `add`, `update` and `restore`, also for a second run after a cut. It is made before the move, and has to be the same after it. The first write on a reader after the move is noted in the proofs as the first. This is [decision-21](../../backlog/decisions/Let-the-shared-rules-lead-each-step-of-a-piece-of-work.md).

### After a cut

The owner connects again, and gives the backup and the files. The rules compare the reader with what each write of the list leaves, as they do for the command line. The page fills in the names from the record on the reader, if it is there already. It offers two ways: go on, or put the backup back. A backup that holds a half install is refused, as today.

### A reader that is newer than the page

`Check` reports an inkswitch, a table or a record of a later version, and `Plan` refuses all but the read (FR-029). What the menu app does with a later record is ISW-77.

### The port

The page sends its own few commands to the stub: begin, data, checksum. It does not use the library's `writeFlash`, which can change an image's header and sends more than is needed. The guard knows the ranges of the whole list before the first write. They are whole sectors, and cannot grow. ISW-82 proves this against the emulated chip.

In that proof only a flash with the test's mark can be written. In the page the guard opens with what the rules give after the yes, and with nothing else.

### Two builds

As in the command line: a build without `untried` has no write in it that was not tried on a reader. The script that makes the public page has no way to switch `untried` on. The page shows which build it is. Until restore was tried on a reader, the normal build reads and saves, and no more.

### How the page is put together

`build.mjs` copies the files, the WebAssembly, the serial library, the loader and the menu app into one folder. It writes the hash of each into the page, and the version and the commit. The page's policy allows its own files and `api.github.com`. The policy names each script by its hash and not by its place, and an import map holds the hash of each module. Chromium 160 and Firefox 162 then run no changed module, and none that comes without a hash. So the modules stay as they are, and a browser that does not know hashes in an import map runs nothing. This is [decision-22](../../backlog/decisions/Build-the-page-from-plain-files-without-a-framework.md).

## Order of the work

1. **Ground:** ISW-82; the crate for the page; models and releases as data; the clickable draft. `lead` and the command line on it can come beside story 1, and has to be there before story 2.
2. **Story 1:** picker, connect, table, backup. Useful alone.
3. **Story 2:** restore on the page. Then the try on a reader, in the order of [quickstart.md](quickstart.md#on-a-reader).
4. **Story 3:** the list for both slots, in the rules and in the emulator; the command `setup`; the choices on the page; going on after a cut.
5. **Story 4:** update of inkswitch.
6. **The maker's older table:** taken by `install` and by the page, or left out by the maintainer's decision. Until then SC-001 holds only for readers with the newer one.
7. **To the public:** the tries on a reader that are left, where it is served from, and the README.

Stories 3 and 4 are built while the try of story 2 waits. They stay in the build with `untried`.

## Complexity Tracking

Nothing to justify.
