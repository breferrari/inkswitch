# P7: read the whole flash in a browser

Task ISW-11, 2026-12-29. The page reads all 16 MB of an emulated chip in Chromium and in Firefox, through the browser's own serial port, and every byte arrives. A reader was read [on 2026-12-31](#on-a-reader).

The module that talks to the chip, `reader.js` with `guard.js`, was in `tests/browser` then. Since ISW-88 it is in [`web/reader`](../../web/reader), and the page here uses it from there.

## What it was run with

| | |
|---|---|
| Page | [`tests/browser/read.html`](../../tests/browser/read.html), served to the same computer alone by `serve.mjs` |
| Library | esptool-js 0.8.1 of 2026-12-28, fixed by its hash in `package-lock.json`. It brings the stub of esp-flasher-stub 1.5.0. The package has a new name since, @espressif/esptool-js: a web installer starts from that one |
| Browsers | Chromium 156.0.8078.159 of Debian and Firefox 162.0.2 of Mozilla, in a virtual machine on the same Mac: Debian's cloud image `debian-13-generic-arm64`, run by vfkit 0.6.4, with gvproxy 0.9.1 for its network |
| Emulator | eink-qemu 0.12.2, machine `x4pro` in download mode, on an Apple silicon Mac |

## Seen without a browser

| Case | Packets of 4096 bytes, the library's read | Packets of 256 bytes |
|---|---|---|
| All 16 MB, to the last byte | Equal, and the chip's own MD5 of its flash too. 83 s | The same. 190 s |
| A byte lost on the way | Found, and that piece was read again | The same |
| A byte changed on the way | Found by the MD5, and that piece was read again | The same |
| The connection gone in the middle | An error, and nothing to save | The same |

In each case the chip's flash was the same afterwards. This is [`emulated_test.mjs`](../../tests/browser/emulated_test.mjs), which runs the page's module without a browser.

## Seen in real browsers

[`usb_port.py`](../../tests/browser/usb_port.py) gives Linux a USB serial port with the ids of the ESP32-S3's own, and the emulated chip is behind it. The browser finds it, lists it as "USB JTAG/serial debug unit", and opens it with its own code, as it would a reader. A script moved the mouse and clicked where a person would: the button, the browser's window to choose a port, and the button to save.

| Case | Chromium | Firefox |
|---|---|---|
| All 16 MB, packets of 4096 bytes | Equal, both MD5 the same, no piece read again. 79.2 s | The same. 70.5 s |
| All 16 MB, packets of 256 bytes | The same. 240.0 s | The same. 199.6 s |
| The cable pulled in the middle | The page says that it ended and that the reader could not be told to restart, and gives nothing to save | The same |

The file that each browser saved was compared with the chip's flash, byte for byte, and was equal. Firefox needed no add-on and no setting to open the port. Mozilla has it [from version 151 on](https://hacks.mozilla.org/2026/05/web-serial-support-in-firefox/).

The reads in packets of 4096 bytes ran on commit d6703ec of pull request 75. The other two rows are from shortly before it: the page then set a baud rate of 921600, and all the rest of the read was the same.

Before that, the page ran once in Brave with a port made in the page. It found two changed bytes in a file to compare with, and the browser refused a try to send something out.

**What this does not show.**

- The restarts at the beginning and at the end. The port in software passes on no reset, and the emulated chip was in download mode from the start.
- A real cable and the USB part of a real chip, with their timing: see [below](#on-a-reader). [Long reads in a browser have failed for owners of such readers](../../specs/001-boot-menu/research-installer-stack.md#3-a-16-mb-backup-in-a-browser). How long a real read takes.
- The serial code of a browser on macOS or Windows, where it is another one than on Linux.

## On a reader

2026-12-31, an Xteink X4 Pro with inkswitch and two firmwares, the same trial page at commit 7452083, Chrome for Testing 160.0.8195.19 on macOS. Nothing was written to it.

| Packets | What was seen |
|---|---|
| 4096 bytes, the library's read | Broken three times in the first 256 KB, so it ended: a packet of 0xbf6 bytes, and two that never came to their end |
| 256 bytes | All 16 MB, both MD5 the same, no piece read again. 73.9 s |

The command line read the same reader over the same cable, and its file equals that of the 256-byte packets in every byte. Why bytes of the long packets are lost was not found out. No other size was tried, and no other browser or system. The page reads in packets of 256 bytes since then.

## What a web installer has to do itself

Read in the source of esptool-js 0.8.1:

1. **Read in pieces.** `readFlash` copies all it has received at each packet. The page reads 256 KB at a time.
2. **Switch the watchdogs off** at the beginning. esptool does it for the ESP32-S3 on its own USB port. The library does not, and [CrossPoint's page](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca0ec20a8fa352ffd8090397b5314f6622d/src/lib/flasher.js) does it too.
3. **Restart with the watchdog** at the end. The library has only the usual reset for this chip on that port, and that one [left a reader standing](two-firmwares-on-a-reader.md#the-restart-at-the-end-of-a-command). What starts afterwards is the open point of ISW-79.
4. **Not ask for the chip's revision** when it starts the stub. For the ESP32-S3 the library reads the address of the older ESP32, 0x3ff5a00c. The emulated chip crashes there. It was not asked on a reader, and the page avoids it. Version 0.8.3 still has it, by its source.
5. **End a broken read.** The stub waits for an answer of 4 bytes with the count that arrived. One of another length ends its read ([command_handler.c](https://github.com/espressif/esp-flasher-stub/blob/v1.5.0/src/command_handler.c)). Then the same piece can be read again, without a restart.
6. **Refuse what it does not need.** The library can write and erase, also through the registers of the flash's controller. All its commands go through one function, and the page puts a list there of those that may pass. `guard_test.mjs` tries every other command, and each way of the library to write. The list lets the stub into the memory, and what runs there could write. So this rests on the stub being the library's own, which the hash in the lock file holds.
7. **Leave the baud rate alone.** It means nothing on the chip's own USB port. For another one the library may close the port and open it again, and if no answer comes, it resets the chip.

The library asks for four packets in flight. The stub of 1.5.0 takes that number and sends one at a time all the same.

## The try on a reader

With the owner's yes. It writes nothing to the flash.

1. `npm ci --ignore-scripts` in `tests/browser`, then `node tests/browser/serve.mjs`, and open the address that it prints.
2. Right before it, `inkswitch backup` with a new file. That command restarts the reader, so a firmware runs between the two reads, and nvs may differ. The chip's own MD5, which the page asks for in the same connection, is the comparison that counts.
3. In each browser, a read in both ways. Write down the times, the pieces that were read again, both MD5, and what differs from the file.
4. Does the reader come back by itself at the end?
5. If it ends before the read begins, the stub may not have started. The reader then waits in download mode with its watchdogs off, and the page did not restart it: take the cable off and press Power. Write down the words of the page.

The sums of the whole flash and the sectors that differ may go into this note. The bytes may not: the flash holds saved networks and their passwords.
