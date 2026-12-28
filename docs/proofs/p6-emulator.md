# P6: the loader and two apps in an emulator

Task ISW-5, done on 2026-12-28. In an emulator the loader starts the app that otadata names, from its own slot, and it can tell a power-on, a restart and a wake from deep sleep apart. No reader was used, so nothing here is a claim about one (principle VI).

## What it was run with

| | |
|---|---|
| Emulator | [eink-qemu 0.12.2](https://github.com/serialx/eink-qemu/releases/tag/0.12.2), machine `x4pro`, on an Apple silicon Mac. File `eink-qemu-xtensa-softmmu-0.12.2-aarch64-apple-darwin.tar.xz`, SHA-256 `2aff3872ee7045573fc872bc51c5e64f694c4900428317743221c7a5c2f69ff4` |
| Built with | ESP-IDF v5.5.5 |
| Image | 16 MB: the loader, the table of plan.md, otadata, two test apps, the menu app |
| Run with | [`tests/emulator/run.py`](../../tests/emulator/run.py), without a network device. Its head says how to build |

The loader is 20,880 bytes of its 32,768.

## What was seen

| otadata names | Slots | What started |
|---|---|---|
| slot 0 | both hold an app | The first app, from app0 |
| slot 1 | both hold an app | The second app, from app1 |
| nothing, it is empty | both hold an app | The menu app |
| slot 1 | slot 1 is empty | The first app, from app0 |
| slot 1 | one bit of slot 1 is changed | The first app, from app0 |
| slot 0 | slot 0 is empty | The menu app, although slot 1 holds a good app |

Each test app restarts itself once and then sleeps once on a timer. The loader's line in the log each time:

| Start | Reset reason of the chip | What the loader says |
|---|---|---|
| Power-on | 1 | no wake |
| `esp_restart()` | 12, a software reset of the CPU | no wake |
| Timer wake from deep sleep | 5 | wake |

No start changed a byte of the flash. With the two apps swapped in the image, the test fails.

## Since ISW-14

The table above is the loader of ISW-5, which left the choice to ESP-IDF. Since 2026-12-28 the loader chooses, and `run.py` has 12 cases for it, all as expected: a power-on opens the menu app, a restart and a timer wake go on with the chosen slot, and a damaged slot, a damaged menu app, both, and a table without a menu app each start what [plan.md](../../specs/001-boot-menu/plan.md) says. An image that is tried and does not start leaves its bytes in the memory that outlives a sleep.

## The clock of the emulated reader

The scripts read the chip's RTC counter, 136,000 ticks a second. Seen on 2026-12-28: it runs on over a restart, a timer wake, a wake by Power and a reset, and never begins anew. With `sleep=off` it runs several times as fast as a reader's while the chip has nothing to do. With `sleep=on` it is no faster than a reader's. On a busy computer it may stand still for a while. So a script counts what a hand does on this clock, and not on the computer's.

## What it means for the loader

- **ESP-IDF falls back without a word to the owner.** If the named slot does not start, it tries the slots below it, then the menu app, and then the slots above. So a damaged second firmware ends in the first one, and nobody is told. The loader's own rules (ISW-14, ISW-15) have to come before that.
- **ESP-IDF checks the whole image at each start, a wake included,** because `CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP` is off. What that costs in time has to be measured on a reader.
- **Reset reason 1 is not only a power-on.** ESP-IDF gives the same number to a brownout and to the super watchdog.

## What it cannot show

- How long a start takes on a reader.
- What the Reset button and the USB connection report on a reader, and whether a button can be read at a wake: that is ISW-9.
- A wake by the Power button, in this proof: only a timer wake was tried here. [`keys.py`](../../tests/emulator/keys.py) has one since.
- Download mode by button, and anything of the installer's USB connection.
