---
id: ISW-92
title: Try the read and the restore of the page on a reader
status: To Do
assignee: []
created_date: '2026-12-29T22:09:42Z'
updated_date: '2027-01-01T18:21:18Z'
field_updated_at:
  content: '2027-01-01T18:21:18.274Z'
labels:
  - phase-4
  - US2
milestone: 002-web-installer
dependencies:
  - ISW-91
references:
  - specs/002-web-installer/spec.md
documentation:
  - doc-2
ordinal: 78000
workflow_history:
  - at: '2026-12-29T22:09:45Z'
    status: To Do
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
For the maintainer, with their own yes for each step and a fresh backup by the command line first. The order is in specs/002-web-installer/quickstart.md, "On a reader".
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [ ] #1 The backup of the page equals that of the command line, and its time is written down (SC-004)
- [ ] #2 The page reaches a healthy reader in download mode through the buttons
- [ ] #3 A restore from the page leaves the flash equal to the backup, and the reader starts
- [ ] #4 What the reader does at the restart after a write is written down
- [ ] #5 A proof in docs/proofs names model, firmware, version and browser (principle VI)
- [ ] #6 The normal build offers restore (FR-009)
- [ ] #7 The cut in the loader and the restore on the page (step 4) were tried with the maintainer's own yes to what the quickstart says there, or the maintainer left it out and the reason is written down. It is not tried if the page did not reach the reader through the buttons
- [ ] #8 What the reader did when the page connected again after a pulled cable is written down
<!-- AC:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
The normal build changes only after the maintainer has seen the proof.

The first try of the page on a reader is also the first time that its writes to the watchdogs' registers, and its question for the flash's id through the controller's registers, go from a browser to a real chip.

Time how long the page takes to read each firmware after the check (ISW-89). It says about half a minute, reckoned from the read of a whole flash. Put the measured figure into web/page/connect.js.

To see in this try, from the build of the restore:
- After a cut, whether the page connects again with the cable left in, and with the cable pulled and plugged in.
- If it does not: whether Power alone brings the reader back into reach, or Reset is needed. The page names Power now.
- What starts in between, if anything does.
- How long the comparison of all 16 MB at the end takes. The page calls it a moment.

If connecting after a cut fails because the wait of 1.5 seconds is too short: look whether the library can send one sync and wait some seconds for its answer, in place of a longer wait.

Also to see: what the reader does when the cable goes while the stub runs. It may stay on with its battery, or turn off at once. The words after a cut depend on it.

ISW-97 changed web/reader/writer.js: it answers the question read, and takes bytes that the rules hold. gate.js is as it was. The restore on the emulated chip was run again with it.

Also to see: whether a reader leaves the stub as the page says while it stays connected: cable off and Power, and if the screen stays as it is, Reset and then Power.

web/page/restore.js changed with ISW-97 too: it writes through web/page/writing.js, which keeps the screen on where the browser can.

On 2026-12-31 the page read a reader for the first time: an Xteink X4 Pro with inkswitch, CrossPoint 2.1.0-dev+2ef913b and XT Licorice 26102901, in Chrome for Testing 160.0.8195.19 on macOS. Nothing was written to it.

- With packets of 4096 bytes, as the library reads, the read broke in each of four tries. The first ones ran while the computer was busy. The last one, on a quieter one, broke three times in the first 256 KB. The command line read the same reader over the same cable without a loss.
- With packets of 256 bytes all 16 MB arrived in 73.9 s, no piece was read again, and the chip's own MD5 was the same. The page reads so since then.
- After such a loss the page could not tell the reader to restart, because the stub still waited in the broken read. The page ends that read now. Not tried on a reader yet.
- The backup that the page saved, that of the trial page and that of the command line are equal in all 16 MB, though the firmware had started in between. The command line takes the backup of the page.
- The time of the backup in the page itself was not measured.

Still to see on a reader: the first write from the page also sends long blocks for the first time in this direction, from the browser to the reader. The bytes of 2026-12-31 were lost on the way from the reader. Look for a try that writes no flash first, or tell the owner before their yes that there is none.

Look also whether the download of the backup arrives by itself in the browser that is used: on a reader it comes minutes after the click, and it was tried with 26 s only (docs/proofs/p12-browser-kept-backup.md).

Time the backup from the click until it is saved. The page reads both firmwares in its first look and only the rest then (ISW-122).

Note how much memory the tab takes during a set-up. The page holds the flash, the archive and sometimes a deleted backup at once, and on a machine with 4 GB a tab was ended for lack of memory, with many pages of the tests open.

After a cut in a set-up from the page: Continue, in the page that began and in one opened anew (ISW-98). The kept list has to find this reader by its address again.
<!-- SECTION:NOTES:END -->
