# inkswitch

Keep more than one firmware on an e-ink reader, and choose between them when it starts.

Readers such as the Xteink X4 Pro have room for two firmwares, but each firmware's own update writes over the other one. The ways around that today need a changed build of the reader firmware, or install the other firmware again on every switch. inkswitch aims at a boot menu that sits outside the firmwares, works with them as they are released, and survives their updates.

## Status

Nothing works on a reader yet. The first feature, the boot menu, is shaped and being built: [its spec](specs/001-boot-menu/spec.md), [its plan](specs/001-boot-menu/plan.md), and the board, `tools/backlog board`.

The facts it starts from are two research notes in the inkslate repository: [dual boot on the X4 Pro](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot.md) and its [follow-up](https://github.com/breferrari/inkslate/blob/main/docs/research/2026-12-27-x4pro-dual-boot-followup.md).

## Contributing

[`AGENTS.md`](AGENTS.md) says how work moves here: specs with [GitHub Spec Kit](https://github.com/github/spec-kit), tasks in [Backlog.md](https://github.com/MrLesk/Backlog.md), one task to one pull request.

## Licence

MIT, in [`LICENSE`](LICENSE). The files that come from Spec Kit keep their own MIT notice, in [`.specify/LICENSE`](.specify/LICENSE).
