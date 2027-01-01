# P11: set up both slots from the page

Task ISW-97, 2026-12-30. In Chromium and in Firefox the page leaves the same 16 MB on an emulated chip as `inkswitch setup` with the same files and names. After a cut, the restore of the page brings the backup back. **No reader was written by the page yet**: the first try is ISW-92, and the set-up is ISW-104. Until then only a build with `--untried` can write.

## What it was run with

`tests/browser/emulated_setup_test.mjs`, with the page of commit 1d09214430 built with `--trial --untried`, eink-qemu 0.12.2 in download mode, and esptool for the command line. The loader was 3092d2b0 and the menu app 7c52825f, by the beginning of their SHA-256. Chromium was the headless one of Playwright (build 1259) on macOS. Firefox ran headless on Debian, and its pages came from the same test through a tunnel. The flashes and the firmwares were made for the test. The port was a stand-in in the page, joined to the chip's serial line.

After that commit only words of the page changed, and the name of a function.

## Seen, the same in both browsers

| The reader before | What it got | Sectors that changed, alike on both sides |
|---|---|---|
| One firmware in the first slot | A second one | 127 |
| One firmware in the second slot | One in the first | 169 |
| Two, the first runs | Two new ones | 119 |
| Two, the second runs | A new one in the first slot | 123 |
| inkswitch and two, the first runs | A new one in the second slot | 16 |
| inkswitch and two, the second runs | A new one in the first slot | 8 |

| Cut with half a packet sent, in | Sectors that were not as before | After the restore, with the page opened anew |
|---|---|---|
| The new firmware | 16 | None |
| The loader | 122 | None |
| The table | 127 | None |
| The record | 14 | None |

The restore of [P10](p10-browser-restore.md) was run again with the same page, because `writer.js` changed: all of its cases, in both browsers, with the same result.

## With one click, 2027-01-01

Task ISW-127. The page of commit caa4c87fd2 saves the backup, writes and checks after one click, and asks nothing in between. The same test was run with it in headless Chromium (build 1259) on macOS, with the same emulator and made firmwares. Each row of both tables came out the same, with the same counts of sectors. The cases of [P10](p10-browser-restore.md) and the backup of `tests/browser/emulated_page_test.mjs` were run too, and passed. Firefox was not run on the emulated chip with this page.

## Seen elsewhere

- `installer/cli/tests/page_setup.rs` holds the page's writes against the command's for each start and each choice, and cuts at the first and the last piece of each write.
- `web/test/setup.test.mjs` has what the emulated chip doesn't do by itself, on a made one: a piece that arrives wrong, a reader that changed after its backup, and what the page says on the next visit after a cut.
- [`setup.py`](../../tests/emulator/setup.py) starts what the same list of writes leaves.

## What this does not show

- A reader, a USB port, and how long a set-up takes there.
- How long a reader answers while its owner chooses, and what it does when the cable goes meanwhile.
- Firmwares as released, written by the page.
- What a cut leaves in real flash.
