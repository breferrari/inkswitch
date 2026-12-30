# P10: restore a backup from the page

Task ISW-91, 2026-12-30. In Chromium and in Firefox the page puts a backup back on an emulated chip, and all 16 MB equal it afterwards, also after a cut. **No reader was written by the page yet**: that try is ISW-92, and until then only a build with `--untried` can write.

## What it was run with

`tests/browser/emulated_restore_test.mjs`, with the page of commit 4ebcb63797 built with `--trial --untried`, eink-qemu 0.12.2 in download mode, and esptool for the command line. Chromium was the headless one of Playwright (build 1259) on macOS. Firefox was 162.0.2, headless on Debian, and its pages came from the same test through a tunnel. The flashes were made for the test, and hold nothing of a real reader.

The port was a stand-in in the page, joined to the chip's serial line. The USB port in software of [P7](p7-browser-read.md) was not used.

## Seen, the same in both browsers

| Case | Seen |
|---|---|
| A backup that the page saved | 31 sectors differed before, none after |
| A backup that the command line saved | The same |
| The command line's own restore of it | It leaves the same 16 MB |
| A loader of zeros | The loader is that of the backup |
| Cut in the first piece, with half a packet sent | 29 sectors were not right. The page opened anew writes them |
| Cut in a firmware, behind a block | 26 sectors, the same |
| Cut in a firmware, before a block | 9 sectors, the same |

Each cut was tried in two ways: with the chip that goes on and still has its write open, and with a chip that starts again after something wrote into its settings.

A case takes 35 to 64 seconds with three chips at once. That says nothing about a reader.

The page never tells the stub that the writes are over. The sum of all 16 MB at the end was right in that state.

Behind the connection the page sends one command and waits for its answer. So the overflow that [P8](p8-browser-write.md) saw, where many questions met a stub that still wrote, can only come up while it connects.

## Seen elsewhere

- The rules are cut at each single piece in `installer/core/tests/lead.rs`.
- `web/test/restore.test.mjs` has what an emulated chip doesn't do by itself, on a made one: a block that is answered and arrives changed, an address that can't be read, a backup of another reader, one from the middle of an install, and one that was changed.

## What this does not show

- A reader, a USB port, and how long a restore takes there.
- That a reader with a damaged loader can be reached over its buttons.
- What a cut leaves in real flash. The emulated one takes a sector whole or not at all.
- Connecting again after a real cable was pulled. The test waits until the chip's file rests, and the page waits 1.5 seconds.
