# P12: a backup that the page keeps by itself

Task ISW-126, 2026-12-31. One click makes the backup. The browser keeps it, and the owner gets one archive as a download. This replaces the folder window and the two downloads of [P9](p9-browser-backup.md). **No reader was connected**: that try is ISW-92.

## In windows of real browsers

Chromium 156.0.8078.159 and Firefox 162.0.2 on Debian, in the virtual machine of [P7](p7-browser-read.md). The page is that of commit 5cfac56, put together with `--trial`. The chip was made in software and stood in for the port, with a made flash of 16 MB. A script pressed the button of the page, so the browser had seen no click of a person when the download came. Since then the page keeps a copy only in the build that can restore one. The other build hands out the same archive and keeps nothing.

| Case | Chromium | Firefox |
|---|---|---|
| The download comes 26 s after the click | It arrives without a question. The flash in it equals the chip's, byte for byte | The same |
| The mouse clicks the file's name on the last screen | The file comes again, as `x4-pro-2026-12-31 (1).zip` | The same, as `x4-pro-2026-12-31(1).zip` |
| A script clicks the name, and no person | No second file within 1.5 s. Why was not looked at | The file comes again |
| A private window | The backup is kept, and the browser asks where to save the file. The window was a separate context of the browser's debugging protocol, not one opened from its menu | The browser refuses the storage. "The backup wasn't saved", and nothing was written |

The archive was also opened with `unzip`, which compares the sums of both files.

## In the tests of the page

`web/test/kept.test.mjs` and `backup.test.mjs`, in both browsers without a window:

- A full storage, one that refuses, one that fails, and one that gives back other bytes: no backup, nothing left behind, and no download. Another try reads nothing from the reader again.
- What a page left that was closed in the middle is no backup, and goes at the next look.
- A second window that looks in the middle of a backup waits, and takes nothing away. Without the lock this test fails.
- A reader that does not answer hides none of the kept backups.
- A deleted one is gone from the storage at once, and Undo brings it back with the same bytes. If the browser refuses that, the row says so.
- Without a reader the kept ones are listed under "About this version", with Delete and Undo. This was run in Chromium only.
- A backup of another reader is in a group of its own, and can only be deleted.

## On the emulated chip

Chromium without a window, with eink-qemu 0.12.2 in download mode.

- `emulated_page_test.mjs`: the backup that the page kept equals the chip's flash, and `inkswitch check --backup` finds it whole. 211 s, with the start of the chip and the look before it.
- `emulated_restore_test.mjs`: 10 of 10. One of them puts back a backup that the page made.
- `emulated_setup_test.mjs`: 10 of 10, in several runs. Five backups took longer than the five minutes that the test gave them, with two chips at once. It gives ten now.

## What this does not show

- A reader, and how long a backup of one takes.
- A disk that is really full. The browser's answer was made up.
- A browser that clears its storage, and a download after many minutes.
- Safari has no serial port, so it was not looked at.
