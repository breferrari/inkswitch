# inkswitch

**Dual boot for e-ink readers.** Keep two firmwares on one reader, and pick one from a boot menu.

Readers such as the Xteink X4 Pro have room for two firmwares, but each firmware's own update writes over the other one. The ways around that today need a changed build of the reader firmware, or install the other firmware again on every switch. inkswitch puts a boot menu outside the firmwares. Each one runs exactly as its project releases it, and switching takes a reset and the reader's own buttons.

## Status

![The boot menu starts HA Paper, and after a reset CrossPoint](docs/boot-menu.gif)

CrossPoint 2.1.0 and HA Paper 0.3.1, both as their projects release them, on one emulated X4 Pro. Recorded with [`record.py`](tests/emulator/record.py), at the speed the emulator gives the reader. They are projects of their own, and not part of this one.

**It works on a real X4 Pro.** `inkswitch install` put the boot menu on it, [both firmwares start from it](docs/proofs/install-on-a-reader.md), and after a sleep the reader goes straight back to the firmware in use.

**What you get**

- **A boot menu** after a power cycle or a reset. Left and Right move, Power starts. Without a key, the firmware you used last starts after 30 seconds.
- **No detour while you read.** Sleep and wake never pass the menu.
- **A way in when a firmware breaks.** If one crashes three times right after its start, the menu opens.
- **A way back.** A full, checked copy of your reader comes before anything is written.

| Command | What it does | Tested on |
|---|---|---|
| `inkswitch check` | Says whether your reader is suitable, and what is on it. Only reads | A reader |
| `inkswitch backup` | Copies the whole flash to a file, and checks the copy. Only reads | A reader |
| `inkswitch install` | Puts the boot menu on, and keeps the firmwares you have | A reader |
| `inkswitch add` | Puts another firmware into the slot you don't use | The emulator |
| `inkswitch restore` | Brings the reader back to a backup, even when it no longer starts | The emulator |
| `inkswitch remove` | Takes inkswitch off, and keeps the firmware you name | The emulator |

In the emulator, each command that writes was also cut off in the middle and run again. The last three are next on the reader, and so is the menu after three crashes. Until then, the commands that write are not in the normal build. Later: putting a firmware back that an update overwrote, right from the menu.

More: [the spec](specs/001-boot-menu/spec.md), [the plan](specs/001-boot-menu/plan.md), and the board, `tools/backlog board`.

## Try what is there

The two commands need Rust and [esptool](https://github.com/espressif/esptool) 5.7 or later:

```sh
cd installer
cargo run -p inkswitch -- check             # looks at the reader on USB
cargo run -p inkswitch -- backup x4pro.bin  # copies its flash
```

Both restart the reader at the end. Keep a backup private: it holds what the reader holds, saved Wi-Fi passwords included. It is made for your account only, and `backup` says so if the disk does not keep that. It does not look at access lists or at the rights of the folder. inkswitch makes no other copy of the whole. While something is written to a reader, pieces of firmware lie beside the backup, in a folder with its name and `.pieces`. Only you can open it. A firmware that you built yourself can have a password built in. If inkswitch was killed, the next run with the same backup removes the pieces, or you delete that folder. Your temporary folder only gets what says what is on the reader, such as the loader, the table, and the names and versions of the firmwares. If a cloud service copies the folder of your backup, it copies the backup, and the pieces while they are there.

The loader and the menu app run in an emulator, without a reader: [`run.py`](tests/emulator/run.py) starts them, [`keys.py`](tests/emulator/keys.py) presses the buttons, [`install.py`](tests/emulator/install.py), [`add.py`](tests/emulator/add.py) and [`remove.py`](tests/emulator/remove.py) start the flash after each step of their command, [`released.py`](tests/emulator/released.py) reads a book in a released firmware, and [`chip.py`](tests/emulator/chip.py) runs the installer itself against an emulated chip. Each says how at its top.

## If you make a firmware

inkswitch asks for no change in your firmware: no other build, no call, no library. This is what your app meets. Most of it was seen in the emulator only. On a reader, one firmware was seen [to start, sleep, wake and be switched](docs/proofs/install-on-a-reader.md). What is not built or not tried says so.

**At a start**

- **After a power cycle or a reset from outside,** esptool's included, the boot menu comes first. Your app starts when it is chosen, or after 30 seconds. It then sees a software reset and not a power-on.
- **After a sleep, a restart of your own, a crash or a watchdog,** your app starts again without the boot menu, and sees the reason it would see otherwise. After three crashes in a row, each within 60 seconds of a start, the menu comes first.
- **The register `RTC_CNTL_STORE0`** is where the loader counts crashes, as long as nobody else uses it. If your app keeps a value there, the loader leaves it alone and counts nothing. ESP-IDF calls the register reserved. [The plan](specs/001-boot-menu/plan.md#what-happens-at-a-start) has the two rare exceptions.
- **The loader is a build of its own,** from ESP-IDF v5.5.5. ESP-IDF's app rollback is on in it. It checks the whole image at each start, a wake included. What that costs on a reader is not measured.

**In the flash**

- **Your image,** the app image and not a merged file that begins at 0, is written byte for byte as you release it. It has to fit 7,995,392 bytes, and to be the only thing in its file: `inkswitch add` refuses one with a signature behind it. Not tried on a reader.
- **The slot** can change: an install puts a single firmware from the second slot into the first. An app that asks which partition it runs from gets another answer then.
- **The table** has two more partitions: the boot menu as `factory`, and inkswitch's record. Each slot is 256 KB smaller, so the second one begins at 0x7B0000. `nvs`, `otadata`, `littlefs` and `coredump` stay where they are.
- **Both firmwares see the same** `nvs`, `otadata`, `littlefs` and card. Nothing keeps their settings and files apart, and what they do to each other was not tried. A fork may use the same folder on the card as its origin: CrossInk 2.1.0 has its settings and the reading progress in `/.crosspoint`, as CrossPoint has.

**At an update**

- **Your own update** should work as before, through `otadata` and the next OTA slot. The other firmware is in that slot, so it is overwritten. The boot menu names it the next time it opens. It will offer to put it back from a copy on the card: that is not built, and no update by a real firmware was tried.
- **An update that you confirm yourself** with `esp_ota_mark_app_valid_cancel_rollback()` is undone if you do not confirm it, as with ESP-IDF's own loader. The boot menu tells the owner once. Seen in the emulator only.
- **An install from a computer** with its own bootloader and partition table should remove inkswitch, and may cut off the other firmware. Not tried.

CrossPoint 2.1.0 and HA Paper 0.3.1, both as released, came up to their first screens from the two slots of one flash image, in the emulator, with a card in it. That is the recording above. In another run, beside a test app, CrossPoint slept in an open book and woke on the same page, without the menu. [What was seen, and what an emulator cannot show](docs/proofs/released-firmware-in-the-emulator.md).

## Where is what

| Folder | What is in it | Start with |
|---|---|---|
| [`bootloader/`](bootloader) | The loader, on ESP-IDF's second-stage bootloader | [`bootloader_start.c`](bootloader/bootloader_components/main/bootloader_start.c) |
| [`menu/`](menu) | The boot menu, an app in a partition of its own | [`menu_main.c`](menu/main/menu_main.c), [`panel/`](menu/main/panel) |
| [`common/`](common) | The C of both that decides and touches no hardware, tested on a computer: the order of a start, the count of crashes, the record, images | [`isw_start.h`](common/include/isw_start.h), [`isw_record.h`](common/include/isw_record.h) |
| [`installer/`](installer) | The installer in Rust. `core` decides, `cli` talks to the reader | [`check.rs`](installer/core/src/check.rs), [`list.rs`](installer/core/src/list.rs), [`add.rs`](installer/core/src/add.rs), [`remove.rs`](installer/core/src/remove.rs) |
| [`profiles/`](profiles) | A folder for each reader model: what is known of it, its pins, its partition table. And where known firmwares keep their version | [`reader.toml`](profiles/xteink-x4-pro/reader.toml), [`firmwares.txt`](profiles/firmwares.txt) |
| [`tests/emulator/`](tests/emulator) | Whole flash images, started in an emulator | [`run.py`](tests/emulator/run.py) |
| [`docs/proofs/`](docs/proofs) | What was seen, on which reader or in which emulator | [The restore on a reader](docs/proofs/p1-read-restore.md) |
| [`specs/`](specs/001-boot-menu) | What it has to do, and the plan with its reasons | [`plan.md`](specs/001-boot-menu/plan.md) |
| [`backlog/`](backlog) | Tasks and decisions | `tools/backlog board` |

The facts it starts from are two research notes in the inkslate repository: [dual boot on the X4 Pro](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot.md) and its [follow-up](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot-followup.md).

## Contributing

[`CONTRIBUTING.md`](CONTRIBUTING.md) is the page to start with. [`AGENTS.md`](AGENTS.md) says how work moves here: specs with [GitHub Spec Kit](https://github.com/github/spec-kit), tasks in [Backlog.md](https://github.com/MrLesk/Backlog.md), one task to one pull request.

## Licence

MIT, in [`LICENSE`](LICENSE). The files that come from Spec Kit keep their own MIT notice, in [`.specify/LICENSE`](.specify/LICENSE). The panel driver and the start of the card follow freeink-sdk (MIT) and the letters are Spleen (BSD-2-Clause): their notices are in [`LICENSES/`](LICENSES).
