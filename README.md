<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/logo-dark.svg">
    <img src="docs/logo-light.svg" width="400" alt="inkswitch">
  </picture>
</h1>

**Dual boot for e-ink readers.** Two firmwares on one reader, and a boot menu to pick from.

<img src="docs/on-a-reader.webp" width="400" alt="An Xteink X4 Pro in a hand: the boot menu lists CrossPoint and CrossInk, CrossInk is chosen, starts, and opens the book">

Love your reading firmware, and want to try another one? Today that means flashing back and forth. With inkswitch both stay on the reader: press Reset, then Power, pick one, and read on.

## What you get

- **A boot menu on the reader itself.** Press Reset, then Power, to open it. Left and Right move, Power starts. Touch nothing, and the firmware you used last starts after 30 seconds.
- **Your book, right where you left it.** Sleep and wake go straight back to your firmware, and never pass the menu.
- **Firmwares as they are released.** No special builds and no patches. inkswitch sits outside them.
- **Room for both.** Each firmware gets a slot of just under 8 MB. The largest one we know of for the X4 Pro has 6.8 MB.
- **One card for both.** The same books in either firmware. [What else they share](docs/two-firmwares-one-card.md) is good to know before you switch.
- **A safety net.** If a firmware crashes three times right after its start, the menu opens, and you pick the other one.
- **Updates go through inkswitch.** With two firmwares on the reader, both slots are marked as read-only, and a firmware that keeps to the mark does not put its own update over the other one. `inkswitch add` brings the new version. [What each firmware does](docs/updates.md).
- **A way back.** Before anything is written, a full copy of your reader is made and checked. One command brings it back.

## How it works

inkswitch replaces the small loader that starts the reader, and adds a menu app in a corner of the flash that no firmware uses. The loader looks at why the reader started: after a sleep it goes on with your firmware, after a reset it opens the menu. That is all it does, in less than 32 KB. [The plan](specs/001-boot-menu/plan.md) has the details and the reasons.

An installer on your computer does the rest, over the reader's own USB port:

| Command | What it does |
|---|---|
| `inkswitch check` | Says whether your reader is suitable, and what is on it |
| `inkswitch backup` | Copies the whole flash to a file, and checks the copy |
| `inkswitch install` | Puts the boot menu on, and keeps the firmwares you have |
| `inkswitch add` | Puts another firmware into the slot you don't use |
| `inkswitch update` | Brings another version of inkswitch, and leaves your firmwares and settings alone |
| `inkswitch restore` | Brings the reader back to a backup, even when it no longer starts |
| `inkswitch remove` | Takes inkswitch off, and keeps the firmware you name |

[What an install changes, and every way back](docs/install-and-ways-back.md) is one page. Read it before you install.

## Try it

You need an X4 Pro, Rust, and [esptool](https://github.com/espressif/esptool) 5.7 or later. Start with the two commands that only read:

```sh
cd installer
cargo run -p inkswitch -- check             # looks at the reader on USB
cargo run -p inkswitch -- backup x4pro.bin  # copies its flash
```

A backup holds what your reader holds, saved Wi-Fi passwords included, so [keep it private](docs/backups.md).

`install`, `add`, `update` and `restore` write to the reader, each with a checked backup and after a typed yes. `remove` is next.

[From one firmware to two](docs/from-one-firmware-to-two.md) goes through all of it, step by step.

No reader at hand? The loader, the menu and the installer also run on an emulated X4 Pro. [AGENTS.md](AGENTS.md#checks) has the commands.

## What comes next

- **Putting a firmware back** that an update overwrote, right from the menu.
- **Touch** in the boot menu.
- **An installer in the browser,** with nothing to set up.
- **More readers.** A model is a folder in [`profiles/`](profiles).

## If you make a firmware

There is nothing to change in it: no other build, no call, no library. [What your app meets under inkswitch](docs/for-firmware-makers.md) is a page of its own.

## Where is what

| Folder | What is in it | Start with |
|---|---|---|
| [`bootloader/`](bootloader) | The loader, on ESP-IDF's second-stage bootloader | [`bootloader_start.c`](bootloader/bootloader_components/main/bootloader_start.c) |
| [`menu/`](menu) | The boot menu, an app in a partition of its own | [`menu_main.c`](menu/main/menu_main.c), [`panel/`](menu/main/panel), and [Free-Ink's display](menu/freeink) |
| [`common/`](common) | The C of both that decides and touches no hardware, tested on a computer: the order of a start, the count of crashes, the record, images | [`isw_start.h`](common/include/isw_start.h), [`isw_record.h`](common/include/isw_record.h) |
| [`installer/`](installer) | The installer in Rust. `core` decides, `cli` talks to the reader, `web` gives the rules to the page | [`check.rs`](installer/core/src/check.rs), [`order.rs`](installer/core/src/setup/order.rs), [`add.rs`](installer/core/src/add.rs), [`update.rs`](installer/core/src/update.rs), [`remove.rs`](installer/core/src/remove.rs) |
| [`web/`](web) | The web installer's page, in the making: `page` draws it, `reader` talks to the chip, `files` saves the backup, and a script puts them together | [`main.js`](web/page/main.js), [`reader.js`](web/reader/reader.js), [`build.mjs`](web/build.mjs) |
| [`relay/`](relay) | A small service that is to pass a release's file from GitHub to the page. It is not online | [`pass.js`](relay/pass.js), [`allowed.js`](relay/allowed.js) |
| [`profiles/`](profiles) | A folder for each reader model: what is known of it, its pins, its partition table. And for all of them the known readers and firmwares: which work, where to get them, and where they keep their version | [`reader.toml`](profiles/xteink-x4-pro/reader.toml), [`firmwares.txt`](profiles/firmwares.txt) |
| [`tests/emulator/`](tests/emulator) | Whole flash images, started in an emulator | [`run.py`](tests/emulator/run.py) |
| [`tests/browser/`](tests/browser) | The page's module for the chip, tried on an emulated one: it looks, it reads, and it writes | [`emulated_page_test.mjs`](tests/browser/emulated_page_test.mjs) |
| [`docs/proofs/`](docs/proofs) | What was seen, on which reader or in which emulator | [The restore on a reader](docs/proofs/p1-read-restore.md) |
| [`specs/`](specs/001-boot-menu) | What it has to do, and the plan with its reasons | [`plan.md`](specs/001-boot-menu/plan.md) |
| [`backlog/`](backlog) | Tasks and decisions | `tools/backlog board` |

The facts it starts from are two research notes in the inkslate repository: [dual boot on the X4 Pro](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot.md) and its [follow-up](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot-followup.md).

## Contributing

[`CONTRIBUTING.md`](CONTRIBUTING.md) is the page to start with. [`AGENTS.md`](AGENTS.md) says how work moves here: specs with [GitHub Spec Kit](https://github.com/github/spec-kit), tasks in [Backlog.md](https://github.com/MrLesk/Backlog.md), one task to one pull request.

The recording shows CrossPoint and CrossInk. They are projects of their own, and not part of this one.

## Licence

MIT, in [`LICENSE`](LICENSE). The files that come from Spec Kit keep their own MIT notice, in [`.specify/LICENSE`](.specify/LICENSE). The panel drivers are those of freeink-sdk (MIT), the start of the card follows it, and the letters are Spleen (BSD-2-Clause): their notices are in [`LICENSES/`](LICENSES).
