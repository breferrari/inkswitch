# P8: write to a flash from a browser

Task ISW-82, 2026-12-29. A test page writes to an emulated chip in Chromium and in Firefox, every byte arrives, and after a cut the next run finishes the work. **No reader was written to**, and this page cannot: it stops at any flash without the mark of the test.

## What it was run with

As in [P7](p7-browser-read.md#what-it-was-run-with): esptool-js 0.8.1 with the stub of esp-flasher-stub 1.5.0, Chromium 156 and Firefox 162 on Debian in a virtual machine, and the machine `x4pro` of eink-qemu 0.12.2 in download mode. The page is [`write.html`](../../tests/browser/write.html), at commit 6790f67. The module that talks to the chip, `reader.js` with `guard.js`, was in `tests/browser` then. Since ISW-88 it is in [`web/reader`](../../web/reader), and the page here uses it from there.

The flash is full of numbers without a pattern, so a change beside a write is seen. Five parts are written: 28 KB at 0x0 with the head of an image, the sector of the table at 0x8000, 288 KB at 0x10000, 68 KB at 0xf50000 and the last sector.

## Which way was proven

- **Not the library's own write.** It can change the head of an image at 0x0. The page sends begin and data itself, the bytes as they are and not compressed.
- **Pieces of 64 KB.** Before a piece the page asks the chip for the MD5 of the place, and leaves it if it is right already. After it, it asks again and stops at the first difference.
- **After a cut the same call goes on.** What counts is what the chip says of its flash, not what the page remembers.
- **A gate before the port.** [`gate.js`](../../tests/browser/gate.js) lets begin and data through only after the mark was seen, only inside ranges that were fixed before, and only as whole sectors, block after block. The commands that erase, end a write or write encrypted stay refused. [`gate_test.mjs`](../../tests/browser/gate_test.mjs) tries each.

## Seen without a browser

[`emulated_write_test.mjs`](../../tests/browser/emulated_write_test.mjs), 28 cases, all as wanted. In each the whole file of 16 MB was compared, sector by sector.

| Case | What was seen |
|---|---|
| All five parts | As wanted to the byte, the head at 0x0 too, and nothing beside them changed. A second run wrote nothing |
| A flash whose mark differs in one bit | Refused. Nothing was written |
| A cut after the begin, in a block, after a block, and between two pieces, in each part that is long enough for it | The flash was half written. The next run left it as wanted |

Each cut was made twice: with the chip started again, and with the stub still running.

## Seen in real browsers

| Case | Chromium | Firefox |
|---|---|---|
| All five parts | As wanted, 37.9 s | The same. 39.9 s |
| The port pulled in the middle, put in again, and the button pressed again | The first run stopped with an error after 14.6 s. The second wrote only the seven pieces that were missing, 29.6 s | The same. 14.6 s and 28.2 s |

After each, the chip's file was compared with what it should be: every byte was as wanted.

## What a web installer has to know

**After a pulled cable the stub most likely still runs.** A reader has a battery, so the chip goes on, and may still be writing its last block when the owner plugs it in again. Whether connecting again restarts it is not known: [ISW-79](two-firmwares-on-a-reader.md#the-restart-at-the-end-of-a-command) saw a reset over USB that did not start the reader again. So a web installer has to be able to join a stub that is already there, as the test does in half of its cuts. The way it can rely on needs no USB: cable off, press Power, connect again.

**Wait before the first question.** The stub finishes its last block before it answers, and the library asks about ten times a second meanwhile. On the emulated chip more than two of its questions did not fit into the 128 bytes of the serial line, and nothing answered after that. Whether this is the stub or the emulator is not known. The USB port of a reader should hold the sender back when it is full, which was not tried. The test waits until the flash is quiet, and a page has to wait too.

**Never send a block twice.** The stub does not look at the number of a block and writes it behind the last one ([command_handler.c](https://github.com/espressif/esp-flasher-stub/blob/v1.5.0/src/command_handler.c)). The gate refuses it, and a piece that went wrong begins anew.

## What this does not show

- A reader. Its first write from a browser is a restore, with its owner's yes: ISW-92.
- How long a real flash takes to erase, and what a real cut leaves in it.
- A reset over USB: the port in software passes none on.
- A browser on macOS or Windows.
- Whether a real chip needs to be told the size of its flash first. The write above 4 MB passed here without that, and with no valid image at 0x0. If one fails on a reader, look there first.
