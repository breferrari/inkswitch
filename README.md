# inkswitch

Keep more than one firmware on an e-ink reader, and choose between them when it starts.

Readers such as the Xteink X4 Pro have room for two firmwares, but each firmware's own update writes over the other one. The ways around that today need a changed build of the reader firmware, or install the other firmware again on every switch. inkswitch aims at a boot menu that sits outside the firmwares, works with them as they are released, and survives their updates.

## Status

**It cannot be installed yet.** The parts are being built and tried in an emulator of the X4 Pro. Only a full backup and a restore were tried on a real one.

| Part | State |
|---|---|
| Loader | Built. After a power cycle or a reset it opens the boot menu. After sleep it goes straight back to the firmware you used |
| Boot menu | It starts and goes on by itself after 30 seconds. Its screen is next |
| `inkswitch check` | Built, not tried on a reader. Says whether a reader is suitable and what is on it. It only reads |
| `inkswitch backup` | Built, not tried on a reader. Copies the whole flash to a file and checks the copy. It only reads |
| Install, add, restore, remove | Not built yet |

More: [the spec](specs/001-boot-menu/spec.md), [the plan](specs/001-boot-menu/plan.md), and the board, `tools/backlog board`.

## Try what is there

The two commands need Rust and [esptool](https://github.com/espressif/esptool) 5.7 or later:

```sh
cd installer
cargo run -p inkswitch -- check             # looks at the reader on USB
cargo run -p inkswitch -- backup x4pro.bin  # copies its flash
```

Both restart the reader at the end. Keep a backup private: it holds what the reader holds, saved Wi-Fi passwords included.

The loader and the menu app run in an emulator, without a reader: [`tests/emulator/run.py`](tests/emulator/run.py) says how.

The facts it starts from are two research notes in the inkslate repository: [dual boot on the X4 Pro](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot.md) and its [follow-up](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot-followup.md).

## Contributing

[`AGENTS.md`](AGENTS.md) says how work moves here: specs with [GitHub Spec Kit](https://github.com/github/spec-kit), tasks in [Backlog.md](https://github.com/MrLesk/Backlog.md), one task to one pull request.

## Licence

MIT, in [`LICENSE`](LICENSE). The files that come from Spec Kit keep their own MIT notice, in [`.specify/LICENSE`](.specify/LICENSE).
