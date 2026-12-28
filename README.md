# inkswitch

**Dual boot for e-ink readers.** Keep two firmwares on one reader, and pick one from a boot menu.

Readers such as the Xteink X4 Pro have room for two firmwares, but each firmware's own update writes over the other one. The ways around that today need a changed build of the reader firmware, or install the other firmware again on every switch. inkswitch aims at a boot menu that sits outside the firmwares, works with them as they are released, and survives their updates.

## Status

![The boot menu starts HA Paper, and after a reset CrossPoint](docs/boot-menu.gif)

CrossPoint 2.1.0 and HA Paper 0.3.1, both as their projects release them, on one emulated X4 Pro. Recorded with [`record.py`](tests/emulator/record.py), at the speed the emulator gives the reader. They are projects of their own, and not part of this one.

**It runs on one real X4 Pro since 2026-12-28.** The boot menu opened there, and [both firmwares started from it](docs/proofs/install-on-a-reader.md). It is not ready for yours: taking it off, adding a firmware and an update were tried in an emulator only.

| Part | State |
|---|---|
| Loader | Built. After a power cycle or a reset it opens the boot menu. After sleep it goes straight back to the firmware you used. If a firmware crashes three times right after its start, the menu opens. On one reader the menu opened after Reset and Power were pressed, and did not open after a sleep. Off by the Power button is probably a sleep too, so Reset is the way in |
| Boot menu | Built. Left and Right move, Power starts. Without a key, the firmware used last starts after 30 seconds. In the emulator it draws on the three panel controllers the X4 Pro is sold with. Used on one reader |
| `inkswitch check` | Used on one reader. Says whether a reader is suitable and what is on it. It only reads |
| `inkswitch backup` | Used on one reader. Copies the whole flash to a file and checks the copy. It only reads |
| `inkswitch install` | Used on one reader, and still left out of the normal build. It ran against an emulated chip through the real esptool, also with a cut in the middle and a second run. After each step, and after a power cut inside most of them, a firmware still starts |
| `inkswitch restore` | Built, not tried on a reader, and left out of the normal build like `install`. Writes a backup back to the reader that it is from, also when the reader's loader or partition table is damaged. It ran against an emulated chip. The same write was done on a reader with esptool alone |
| `inkswitch remove` | Built, not tried on a reader, and left out of the normal build like `install`. Takes inkswitch off and keeps the firmware you name, after a backup of its own. In the emulator the reader was started after each step, and the firmware that stayed updated itself afterwards |
| `inkswitch add` | Built, not tried on a reader, and left out of the normal build like `install`. Puts a firmware's released file into the slot you don't use, after a backup of its own. In the emulator the firmware that stayed started after each step and after each cut, and CrossPoint 2.1.0 and HA Paper 0.3.1 both started afterwards. CrossPoint had no card there, and got as far as saying so |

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
