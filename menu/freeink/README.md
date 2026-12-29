# The display part of freeink-sdk

`sdk/` is [freeink-sdk](https://github.com/Free-Ink/freeink-sdk) at one commit, as a git submodule. The menu app uses its display, the drivers of the panels that the profile names, and its layer for ESP-IDF. MIT License, in [`LICENSES`](../../LICENSES).

- Fetch it once in each clone and worktree: `git submodule update --init`. Its own submodules are not needed.
- `stored_voltage.cpp` stands in for the SDK's `UcVcom.cpp`, which writes to `nvs`. That belongs to the firmwares.
- To take a newer commit: check it out in `sdk/`, compare its LICENSE and NOTICE with ours, run `tests/emulator/keys.py`, and commit the new pointer.
