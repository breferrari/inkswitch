# The display part of freeink-sdk

`sdk/` holds files of [freeink-sdk](https://github.com/Free-Ink/freeink-sdk) at commit `96fae03e97cc4cab26de6927b12d3d61acacb62c`, each at its own path and without a change: its display, the drivers of the panels that the profile names, and its layer for ESP-IDF. MIT License, in [`LICENSES`](../../LICENSES). They are a copy, so that a build of today can be made again without the other repository.

- `sdk.sha256` has the sum of each file. `cd menu/freeink/sdk && shasum -a 256 -c ../sdk.sha256` checks them, and CI does too.
- `stored_voltage.cpp` stands in for the SDK's `UcVcom.cpp`, which writes to `nvs`. That belongs to the firmwares.
- To take a newer commit: copy the same paths, write the sums again, name the commit here, and run `tests/emulator/keys.py`.
