# P8: write to a flash from a browser

Task ISW-82, 2026-12-29. A test page writes to an emulated chip in Chromium and in Firefox, every byte arrives, and after a cut the next run finishes the work. **No reader was written to**, and this page cannot: it stops at any flash without the mark of the test.

## What it was run with

As in [P7](p7-browser-read.md#what-it-was-run-with): esptool-js 0.8.1 with the stub of esp-flasher-stub 1.5.0, Chromium 156 and Firefox 162 on Debian in a virtual machine, and the machine `x4pro` of eink-qemu 0.12.2 in download mode. The page is [`write.html`](../../tests/browser/write.html), at commit 6790f67.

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

**Leave a chip alone that is still writing.** The stub finishes its last block before it answers. The library asks about ten times a second meanwhile, and more than two of its questions do not fit into the 128 bytes that the emulated chip's serial line holds. After that the stub never answered again. The test waits until the flash is quiet. On a reader the page restarts the chip when it connects, and its USB port holds the sender back when it is full, so this is not expected there. That was not tried.

## What this does not show

- A reader. Its first write from a browser is a restore, with its owner's yes: ISW-92.
- How long a real flash takes to erase, and what a real cut leaves in it.
- A reset over USB: the port in software passes none on.
- A browser on macOS or Windows.
