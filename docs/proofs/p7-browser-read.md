# P7: read the whole flash in a browser

Task ISW-11, 2026-12-29. **No reader was read yet.** The page is there, and it reads an emulated chip whole. What is open is the try on a reader, in Chrome and in Firefox.

## What it was run with

| | |
|---|---|
| Page | [`tests/browser/read.html`](../../tests/browser/read.html), served to the same computer alone by `serve.mjs` |
| Library | esptool-js 0.8.1 of 2026-12-28, fixed by its hash in `package-lock.json`. It brings the stub of esp-flasher-stub 1.5.0 |
| Emulator | eink-qemu 0.12.2, machine `x4pro` in download mode, on an Apple silicon Mac |

## Seen on an emulated chip

| Case | Packets of 4096 bytes, the library's read | Packets of 256 bytes |
|---|---|---|
| All 16 MB, to the last byte | Equal, and the chip's own MD5 of its flash too. TIME_L | The same. TIME_S |
| A byte lost on the way | Found, and that piece was read again | The same |
| A byte changed on the way | Found by the MD5, and that piece was read again | The same |
| The connection gone in the middle | An error, and nothing to save | The same |

In each case the chip's flash was the same afterwards. This is [`emulated_test.mjs`](../../tests/browser/emulated_test.mjs), which runs the page's module without a browser.

The page itself ran once in Brave, whose engine is Chromium's, with a port that led to the emulated chip. The read of 16 MB was equal, in 80 s. The page found two changed bytes in a file to compare with, and the browser refused a try to send something out.

**What this does not show.** Whether a browser loses bytes on a real port, which is what has failed for owners of these readers ([the research](../../specs/001-boot-menu/research-installer-stack.md#3-a-16-mb-backup-in-a-browser)). How long a real read takes. Whether the restarts at the beginning and the end work.

## What a web installer has to do itself

Read in the source of esptool-js 0.8.1:

1. **Read in pieces.** `readFlash` copies all it has received at each packet. The page reads 256 KB at a time.
2. **Switch the watchdogs off** at the beginning. esptool does it for the ESP32-S3 on its own USB port. The library does not, and [CrossPoint's page](https://github.com/crosspoint-reader/crosspoint-tools/blob/a329bca0ec20a8fa352ffd8090397b5314f6622d/src/lib/flasher.js) does it too.
3. **Restart with the watchdog** at the end. The library has only the usual reset for this chip on that port, and that one [left a reader standing](two-firmwares-on-a-reader.md#the-restart-at-the-end-of-a-command). What starts afterwards is the open point of ISW-79.
4. **Not ask for the chip's revision** when it starts the stub. For the ESP32-S3 the library reads the address of the older ESP32, 0x3ff5a00c. The emulated chip crashes there. What a real one does was not tried.
5. **End a broken read.** The stub waits for an answer of 4 bytes with the count that arrived. One of another length ends its read ([command_handler.c](https://github.com/espressif/esp-flasher-stub/blob/v1.5.0/src/command_handler.c)). Then the same piece can be read again, without a restart.
6. **Refuse what it does not need.** The library can write and erase, also through the registers of the flash's controller. All its commands go through one function, and the page puts a list there of those that may pass. `guard_test.mjs` tries every other command, and each way of the library to write.

The library asks for four packets in flight. The stub of 1.5.0 takes that number and sends one at a time all the same.

## The try on a reader

With the owner's yes. It writes nothing to the flash.

1. `npm ci` in `tests/browser`, then `node tests/browser/serve.mjs`, and open the address that it prints.
2. Right before it, `inkswitch backup` with a new file. That command restarts the reader, so a firmware runs between the two reads, and nvs may differ. The chip's own MD5, which the page asks for in the same connection, is the comparison that counts.
3. In each browser, a read in both ways. Write down the times, the pieces that were read again, both MD5, and what differs from the file.
4. Does the reader come back by itself at the end?

The sums of the whole flash and the sectors that differ may go into this note. The bytes may not: the flash holds saved networks and their passwords.
