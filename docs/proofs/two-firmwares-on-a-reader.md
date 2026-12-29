# CrossPoint and CrossInk on one reader

Tasks ISW-51, ISW-38 and ISW-35, on 2026-12-29. The reader went back to its state before inkswitch, got inkswitch with the new table, and then a second firmware. Both start from the boot menu. One unit was used, so this says nothing yet about another one (principle VI).

## What it was run on

| | |
|---|---|
| Reader | Xteink X4 Pro, the unit of [the first install](install-on-a-reader.md) |
| Firmwares | CrossPoint 2.1.0-dev+2ef913b in the first slot. CrossInk 2.1.0 in the second, `firmware-x4-pro-v2.1.0.bin` as its project released it, 5,870,176 bytes, SHA-256 `77e76a2d`... |
| inkswitch | Commit d9b1e88, with the texts of c837ecc: installer, loader and menu app |
| Tool | esptool 5.7.0 on macOS, over the reader's own USB |

## The run

1. `backup` of the reader with the first table. `check` said that another build of inkswitch is on it, and what to do.
2. `restore` of the backup from before the first install. The write took between 70 and 80 s, and the chip's MD5 was that of the backup.
3. `install`. All five steps were written, and each was compared with the chip. The second firmware moved from 0x7F0000 to 0x7B0000.
4. `add` of CrossInk, over the CrossPoint in the second slot. It made its own backup first, wrote both steps, and compared each.

No step had to be repeated.

## What was seen afterwards

By the owner's words, and in a video of 68 s that is not in the repository:

- Both firmwares start from the boot menu. The video shows CrossInk, the menu, CrossPoint, the menu, and CrossInk again.
- The menu names both, marks the one used last, and has no version for CrossInk.
- Both open the same book at 19 %: page 8 of 20 in CrossPoint, 8 of 21 in CrossInk.
- From "Starting ..." to the firmware's own first picture it takes about 4 s, read from one frame per second.
- The clock of CrossInk is one hour behind that of CrossPoint. Why was not looked at.
- The Home button works in CrossPoint and does nothing in CrossInk. The likely cause is in the settings, not in inkswitch: without a file of its own, CrossInk 2.1.0 takes over CrossPoint's `settings.json` and saves it as `crossink-settings.json` ([source](https://github.com/uxjulia/CrossInk/blob/v2.1.0/src/CrossPointSettings.cpp)). The tap on Home is 0 there, which CrossInk reads as "Ignore"; its own number for going home is 23. Setting it again in CrossInk was not tried yet.
- **Reset alone does not open it.** It turns the reader off, and the last picture stays on the screen. Power then starts it, and the menu opens. CrossInk's manual says the same of a reader without inkswitch: "press and release the Reset button, then quickly press and hold Power" ([user guide, 2.1.0](https://github.com/uxjulia/CrossInk/blob/v2.1.0/docs/user-guide.md)). That the reset lets go of the pin that holds the power is a conclusion from [the research](../../specs/001-boot-menu/research.md), and was not measured.

## The restart at the end of a command

Task ISW-79, on 2026-12-29, on the same unit, with esptool 5.7.0 on a Mac. Nothing was written to the flash.

| Done | Seen |
|---|---|
| `check`, which ended with `--after hard-reset` | The old picture stayed, with the light off. Power did nothing with the cable in. With the cable off, Power opened the boot menu |
| `check` again, and 4 s later a question to the chip without a reset | "Stub flasher is already running": the chip had not restarted |
| Then `--after watchdog-reset` | The boot menu came by itself, with the cable in and no button pressed. After its 30 seconds it started CrossPoint |
| The stub started anew, then esptool's watchdog reset once more, with the port read after it | The chip said `rst:0x15 (USB_UART_CHIP_RESET)`, and the loader "reset reason 21, by hand" |

So the watchdog ends what `hard-reset` left standing. The reason the loader sees is a reset over USB, not the watchdog. What causes that one is not known, and neither is whether another computer does the same. A loader that sees the watchdog as the reason starts the chosen firmware instead of the menu, by its code.

esptool's documentation names a case close to this one: over the chip's own USB, `hard-reset` is a reset of the core alone, a chip whose download mode was entered with the buttons stays in it, and "the `--after watchdog-reset` option must be used" ([troubleshooting](https://github.com/espressif/esptool/blob/v5.7.0/docs/en/troubleshooting.rst)). Here download mode was entered over USB, and the stub was still running, so that is not shown to be the same cause. The same page calls the watchdog reset "a hack", which can differ between revisions of a chip, and is not there in secure download mode. The option is in esptool since 4.9.0, and inkswitch takes none before 5.7.

CrossPoint's installer for the browser says the same of this model, in a comment: the X4 Pro and the X4 Classic "can't be rebooted over serial" and "need a full power cycle" ([FlashTools.jsx](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca0ec20a8fa352ffd8090397b5314f6622d/src/pages/install/FlashTools.jsx), read on 2026-12-29).

Seen on one reader and one Mac: `hard-reset` left it standing three times that day, and the watchdog brought it back both times it was tried. Not tried: the watchdog at the end of a command that wrote, a reader whose download mode was entered with the buttons, and another computer. The emulator cannot show any of this, because its chip has no such USB: there only the option and the texts are held.

## Sleep and wake, and a newer loader and menu

Tasks ISW-49, ISW-53, ISW-54 and ISW-57, later on 2026-12-29, on the same unit and with the same two firmwares.

**Before, with the loader and the menu app of the run above.** The owner filmed three sleeps and three wakes of a book in each firmware, without a cable. The times are from the sound of the button and the change of the screen, 20 frames per second, so they are good to about 0.1 s. One sleep in CrossPoint had a wrong press, by the owner's words.

| From the press of Power | CrossPoint, in a book | CrossInk, in a book |
|---|---|---|
| Wake, to the first change on the screen | 2.9 to 3.1 s | 2.7 s |
| Wake, to the page | 3.7 to 3.9 s | about 6.2 s |
| Sleep, to the finished picture | 4.9 to 5.6 s | 2.9 to 3.6 s |

At a sleep the light goes off after about 1.3 s, and CrossPoint then flashes the screen and draws the cover. The loader does not run there.

**The write.** After a new backup that was compared with the chip, and with the owner's yes, esptool wrote two parts by hand: the menu app at 0xF50000, then the loader at 0. Both are the build of commit b9fccc6. Table, slots, nvs, littlefs, otadata and record were not written. The loader's write took 0.2 s and the menu app's 1.1 s. Both were compared with the files afterwards.

**After it,** by the owner's words:

- The boot menu opens, and a tap on CrossInk starts it. CrossPoint ran after that too. With which key or tap was not said, but only the menu changes which firmware starts. Asked again after the next update, the owner said that the tap on the other firmware worked too.
- Waking is quicker in both. It was not timed.
- CrossInk showed its "What's New" again. It keeps the note that it was read in `/.crosspoint/state.json` on the card, and CrossPoint saves the same file without it ([CrossInk 2.1.0](https://github.com/uxjulia/CrossInk/blob/v2.1.0/src/CrossPointState.cpp)). That this is the cause here is a conclusion from the source.

**Power and Reset together.** In a second video, before the write, the owner taps Reset with a finger at Power, and the menu opens without another step.

## The first `inkswitch update`

On 2026-12-29, on the same reader, with its owner's yes for each run:

- **With the build that was on it,** the menu app and the loader of b9fccc6, read back from the chip. The command said that this build is on the reader already, and made no backup and no write. It took 6 seconds.
- **With the build of 4bf3e47.** It made a full backup and compared it with the chip, wrote the menu app and then the loader, and compared both with the chip. It took 100 seconds, most of it for the backup.
- **After it,** by the owner's words, the menu opens and both firmwares start.

**From the normal build,** the one that has `update` since commit 10d748a, later the same day: `check` named the reader, its partitions and its loader, and `update` with the build of 4bf3e47 said that this one is on the reader already. Neither wrote anything. Each took 6 seconds.

No write was cut off there. That was tried in [the emulator](update-in-the-emulator.md) alone.

## Not known yet

- What each firmware does to the settings of the other, on a reader. In the emulator [it was tried later](two-firmwares-one-card.md), and that explains the clock and the Home button.
- How long a wake takes with the newer loader, and how long one takes without inkswitch.
- Whether the touch and the clock of each firmware are as before after a tap in the menu.
- The battery after a night asleep from the menu, which holds the power of the touch chip off.
- What the menu does on a reader after three crashes, a sleep and a wake.
- A touch chip at its second address.
- Twenty switches, and `remove`.

## The stock firmware in the second slot

On 2026-12-29, on the same reader, its owner asked for the maker's own firmware beside CrossPoint. It is the first time that it ran under inkswitch on a reader.

| | |
|---|---|
| Firmware | XT Licorice 26102901, from [Xteink's list](https://www.xteink.com/pages/firmware). The full package has the SHA-256 `25510670dc60c5ea87835ffe74efeb52af5e369c04dc9fa9f183cab61ebf66d0` |
| What was written | Only its app: the bytes of the package from 0x10000 on, 6,446,912 of them, SHA-256 `ea26cc60a214ab1cbd456f5c1c02eaea032cb5f3c19062ce92005cd26cbfaf59`. They were taken out by hand. The app's own hash and checksum fit |
| Command | `inkswitch add --slot 2`, the normal build of af8237d, in place of CrossInk 2.1.0 |
| Before | A full backup, equal to the chip by MD5 |
| After | The chip has what was written |

In the owner's video of 35 seconds:

- Licorice draws on the real panel after the boot menu, with its home screen and a book from the card.
- Reset opens the menu, with Licorice as the last used. CrossPoint starts from it, and its home screen has its book.
- Reset opens the menu again, now with CrossPoint as the last used. Licorice starts, and opens a book.

**Sleep and wake.** Licorice has a setting for its Power button, and the owner tried both choices:

| Power button in Licorice | What the owner saw |
|---|---|
| Long press, as it was set on this reader | A tap does nothing. A hold turns the reader off. The next press of Power opens the boot menu, and Licorice, chosen there, goes back to the book |
| Short press | It sleeps, and wakes into Licorice without the menu |

So after the hold the loader saw a start from off. In the emulator the hold is a deep sleep and a wake. One thing that the emulator lacks is the line that keeps the reader powered: by [CrossPoint's source](https://github.com/crosspoint-reader/crosspoint-reader/blob/2.1.0/lib/hal/HalPowerManager.cpp#L113-L131) the next press is a cold start if a firmware does not hold it. Whether that is the reason here was not looked at.

The menu shows the version of Licorice as `87a73a0e-dirty`, which its app description says. The rule for its real one came after this run. The record on the reader keeps the first until the firmware is written again, which is a write with its owner's yes.

Not seen: its own update, a start from the first slot, and what it changed in the settings that both share. Its owner was told not to take an update inside it until that was tried in the emulator (ISW-106).
