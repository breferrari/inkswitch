# P9: save a backup from the page

Task ISW-90, 2026-12-30. In Chromium the page saves the backup of an emulated chip into a folder that was picked in the browser's own window. In Firefox it hands out two downloads and checks what comes back. **No reader was read by the page yet**: that try is ISW-92.

The page has no folder window any more. How it keeps a backup now is in [P12](p12-browser-kept-backup.md).

## What it was run with

The virtual machine, the browsers, the emulator and the USB port in software are those of [P7](p7-browser-read.md): Chromium 156.0.8078.159 and Firefox 162.0.2 on Debian, eink-qemu 0.12.2 in download mode. The flash was made for the test: the shipped table, one made firmware in the first slot, and nothing of a real reader.

The page was that of commit 19088c9 in Chromium and of fe89a30 in Firefox, put together with `--trial`. Everything was done with the mouse in the browsers' own windows.

## Seen in Chromium

| Done | What came of it |
|---|---|
| The folder window closed | "No folder was chosen. Nothing was read yet." |
| The desktop picked | Chromium says itself that a site can't open this folder, and offers to choose another. The page gets nothing until then |
| Another folder picked | Chromium asks whether the site may edit files in it. "Don't Allow" is the answer it marks. The page says beforehand that this question comes |
| A folder on a disk of 10 MB | "The disk is full", with Chromium's own reason. An empty file with the name of the backup was left. The page names it and its folder, and says to delete it |
| Then a folder that has a file with the name already | Saved as `x4-pro-2026-12-30-2.bin` and `.bin.toml`, without another read. The older file kept its bytes |

The saved flash has the SHA-256 of the chip's file.

## Seen in Firefox

| Done | What came of it |
|---|---|
| Read, then both files downloaded, with a file of that name in the folder before | Firefox called the large one `x4-pro-2026-12-30(1).bin` and left the small one's name. The large one has the SHA-256 of the chip's file |
| The older file and the new one given back | Refused, and still "Not saved yet" |
| The right two given back | "Your backup is saved" |

So a browser can part the two names, and the command line looks for the description under the name of the flash. Since this try the page says which name the small file needs. A test holds that sentence. It was not tried again in Firefox by hand.

## Seen without a window

`tests/browser/emulated_page_test.mjs` saves the backup of an emulated chip from the page, and gives it to `inkswitch check --backup`, which finds it whole. 76 seconds, with the start of the chip and the look before it.

A close that does not come back and a file that comes back changed were made up in the page's tests: no disk was found that does either.

## What this does not show

- A reader, and how long it takes to read one from this page.
- The folder windows of macOS and Windows, and which folders they refuse.
- A disk that is pulled while the page writes.
