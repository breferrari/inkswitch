# Contributing to inkswitch

What helps most right now: facts about readers, a second pair of eyes on the [plan](specs/001-boot-menu/plan.md), and what the maker of a firmware needs from it. [Where is what](README.md#where-is-what) is a map of the code.

## Report a problem, or ask for something

Open an [issue](https://github.com/breferrari/inkswitch/issues). For a problem, say what you did, what you expected, what happened, and the commit you used. If it is about a reader, add its model and the name and version of its firmware.

If you make a firmware, tell us where inkswitch would get in your way. [What it means for your firmware](docs/for-firmware-makers.md) is a page of its own.

## Change something

- **A small fix,** of a bug or of wording: open a pull request from a fork. It needs no issue.
- **Anything larger:** open an issue first. It becomes a task, and you can say there that you want to build it. Then open a draft pull request early, so that others see it is taken.

One pull request does one thing. [How work moves](AGENTS.md#how-work-moves) has the whole way, and the rules for code, under [Checks](AGENTS.md#checks), what the code has to keep to. That file is written for people and for coding agents.

## Try it without a reader

You need no reader. The shared C code and the installer are tested on a computer, and the loader and the menu in an emulator. [Checks](AGENTS.md#checks) lists the commands. Run those for the part you changed, and say in the pull request what you ran and what you did not.

## What never goes into the repository

- **A firmware image,** not even a released one. The tests take the path of a file you have. The few header bytes in the [test data](common/testdata/README.md) are the exception.
- **A backup of a reader, or a part of one.** It holds saved networks and their passwords.
- **Code from another project without its notice.** Say where it came from, and add its licence to [`LICENSES/`](LICENSES).

## Try it on a reader

`check` and `backup` only read, and what they say about your reader helps. `install`, `add`, `update` and `restore` write, after a typed yes, and worked on one reader so far. `remove` and `restore --other-reader` are not in the normal build yet: they need `--features untried`. Make a backup first, and keep it.

## Licence

inkswitch is under the [MIT License](LICENSE). What you contribute is under it too.
