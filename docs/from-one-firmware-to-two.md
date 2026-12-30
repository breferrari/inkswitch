# From one firmware to two

Step by step, for an Xteink X4 Pro with one firmware on it. At the end it has two, and a boot menu to choose from.

**Today this is for people who build software.** inkswitch has no release yet, so you build its loader and its menu app yourself, with ESP-IDF. If you never used that, plan an afternoon for it.

**What is behind this page.** One X4 Pro, on 2026-12-28 and 29, from one Mac:

| Step | On that reader | On an emulated one |
|---|---|---|
| `check`, `backup` | yes | yes |
| `install`, and the boot menu | yes | yes |
| `add`, with CrossInk 2.1.0 beside a development build of CrossPoint | yes, before the installer compared the revisions of the chip | yes, with that |
| `restore` of a backup of the same reader | yes, while it still started | yes, also with its start damaged |
| The restart at the end of a command | by hand with esptool, not yet by inkswitch itself | it cannot show that |

[The proofs](proofs/two-firmwares-on-a-reader.md) have the details. Linux, Windows and a second reader were not tried.

## The way back comes first

In step 3 you make a **backup**: one file with the whole flash of your reader. This brings the reader back to that moment. On a reader it was tried while that one still started, and with a damaged start on an emulated one:

```
inkswitch restore before.bin
```

The file also holds your saved Wi-Fi passwords. [Keep it private](backups.md), and keep it in two places. [Every other way back](install-and-ways-back.md#every-way-back) is on a page of its own. Read that one before step 4.

## 1. What you need

- **A USB cable that carries data.** Some only charge.
- **A reader that is open over USB.** [By their owners' reports](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/README.md#usb-locked-devices-xteink-unlocker) some are sold with that closed. The computer may not see such a reader at all, or `check` in step 3 says why not. It changes nothing.
- **[Rust](https://rustup.rs),** for the installer.
- **[ESP-IDF v5.5.5](https://docs.espressif.com/projects/esp-idf/en/v5.5.5/esp32s3/get-started/index.html),** this version, with the tools for the ESP32-S3.
- **[esptool](https://github.com/espressif/esptool) 5.7 or later,** which talks to the reader: `python3 -m pip install "esptool>=5.7"`

ESP-IDF brings an older esptool of its own, and inkswitch refuses that one. So build in one terminal, and use the reader from another, where ESP-IDF's `export.sh` was not run. Or name the right one with `--esptool <file>`.

## 2. Build inkswitch

In the terminal with ESP-IDF:

```sh
git clone --recurse-submodules https://github.com/breferrari/inkswitch
cd inkswitch
idf.py -C bootloader bootloader
idf.py -C menu app
mkdir inkswitch-build
cp bootloader/build/bootloader/bootloader.bin menu/build/inkswitch_menu.bin inkswitch-build/
```

`inkswitch-build` now has the two files that go onto the reader. In the other terminal, in the same `inkswitch` folder, build the installer. Cargo puts it where your shell finds it:

```sh
cd installer
cargo install --path cli
cd ..
```

## 3. Look, and make the backup

Charge the reader, switch it on, and connect it. These two commands write nothing to it:

```sh
inkswitch check
inkswitch backup before.bin
```

`check` should name the Xteink X4 Pro and what is in its two slots, `app0` and `app1`. Many firmwares are called `arduino-lib-builder` there: that is a library they are built with. If it gives a reason why inkswitch cannot be installed, stop here: that reason will not go away with another try. If it finds no reader, try another cable and another USB port first, and then [the buttons](install-and-ways-back.md#when-the-reader-no-longer-starts).

`backup` takes about a minute and a half, and ends with "The backup is whole". Beside `before.bin` there is now `before.bin.toml`. Keep both.

**After each command the reader should restart by itself.** Its light may be off then. If the old picture stays, take the cable off and press Power. If that does not help, press the reset button, the small one beside the card, and then Power.

## 4. Install the boot menu

```sh
inkswitch install --backup before.bin --build inkswitch-build
```

It asks for a name for your firmware, as the menu will show it, and says what it is going to write. Nothing is written until you type `yes`. Leave the cable in and the computer awake until it is done. If it is cut off, **do not reset the reader**: run the same command again, and it goes on.

Your firmware, its settings and your card stay. When it is done, press Reset and then Power: the boot menu opens, with one firmware in it. Press Power to start it.

## 5. Add the second firmware

Download the file **for an update**, for the **X4 Pro**. That is one app alone, and not an image of the whole flash:

| Firmware | The file, for the version named |
|---|---|
| [CrossPoint](https://github.com/crosspoint-reader/crosspoint-reader/releases) | `crosspoint-2.1.0-x4pro.bin` |
| [CrossInk](https://github.com/uxjulia/CrossInk/releases) | `firmware-x4-pro-v2.1.0.bin` |
| [HA Paper](https://github.com/daangeijs/ha-paper/releases) | `firmware.bin` of 0.3.1. Never on a reader with inkswitch so far, and in the emulator [its settings did not last](proofs/released-firmware-in-the-emulator.md#a-firmware-with-partitions-of-its-own) |

`add` looks at the file before it writes. It refuses one for another chip, a damaged one, and one with more in it than the app, and says why. It cannot see that a file is for another reader with the same chip, so look at the name twice.

```sh
inkswitch add firmware-x4-pro-v2.1.0.bin --backup before-add.bin
```

It makes a new backup first, asks for a name, and waits for your `yes`. The new firmware goes into the slot that you don't use. If there was something in it, that is only in the backup afterwards.

## 6. Choose

Press Reset, and then Power. The menu lists both. Left and Right move, Power starts. From then on the reader wakes into the firmware you chose, without the menu.

Good to know now:

- **Sleep and off are two things.** From sleep the reader goes back to where you were. After it was really off, the menu opens, and starts the last used firmware after 30 seconds. In XT Licorice, set the Power button to a short press: then it sleeps. A long press turns the reader off.
- [What two firmwares on one card do to each other](two-firmwares-one-card.md). In short: put the reader to sleep before you press Reset.
- [What an update of a firmware does](updates.md). In short: with two firmwares, `inkswitch add` brings the new version, and a firmware refuses its own update.
