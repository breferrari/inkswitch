---
id: ISW-112
title: Keep a firmware from writing over the other one
status: Done
assignee:
  - '@breferrari'
created_date: '2026-12-30T10:29:09Z'
updated_date: '2026-12-30T16:06:44Z'
field_updated_at:
  status: '2026-12-30T16:06:44.634Z'
  assignee: '2026-12-30T11:21:05.777Z'
  content: '2026-12-30T16:06:44.634Z'
labels:
  - phase-5
milestone: 002-web-installer
dependencies:
  - ISW-111
references:
  - specs/001-boot-menu/spec.md
  - specs/002-web-installer/spec.md
  - docs/proofs/stock-update-in-the-emulator.md
  - docs/research/2026-12-30-keep-one-firmware-from-the-other.md
decisions:
  - decision-26
ordinal: 98000
workflow_history:
  - at: '2026-12-30T10:29:12Z'
    status: To Do
  - at: '2026-12-30T11:21:05Z'
    from: To Do
    status: In Progress
  - at: '2026-12-30T14:46:37Z'
    checked: {ac: [3, 5, 6]}
  - at: '2026-12-30T16:06:44Z'
    from: To Do
    status: Done
    checked: {ac: [1, 2, 6]}
---

## Description

<!-- SECTION:DESCRIPTION:BEGIN -->
ESP-IDF has a flag readonly for a partition (bit 1 of the flags, PART_FLAG_READONLY). esp_partition_write and esp_partition_erase_range then answer ESP_ERR_NOT_ALLOWED. With it on app0 and app1 in our table, a firmware's own library refuses to write either slot, and no firmware is changed.

Tried on 2026-12-30 in eink-qemu 0.12.2 with XT Licorice 26102901 in slot 2 and CrossPoint 2.1.0 in slot 1, one run each, with the same taps:
- System font from the card: without the flag 0x10000 to 0x210000 was written. With it nothing in that slot, and the screen says 'Install failed'.
- Update from the card: without the flag CrossPoint was replaced. With it nothing changed, and the screen says 'Install failed. The current system was not changed'.

The cost: an update from inside a firmware is refused too, over Wi-Fi as well. It would have replaced the other firmware. An owner updates with inkswitch add.

Read, not tried: CrossPoint 2.1.0 and CrossInk 2.1.0 write a slot with the same functions, or with esp_ota_begin. Code that calls esp_flash_write itself would pass. A firmware built with an ESP-IDF that does not know the flag would pass too.

The menu app writes a slot when it puts a firmware back from the card (behind a build switch), so that needs another way.
<!-- SECTION:DESCRIPTION:END -->

## Acceptance Criteria
<!-- AC:BEGIN -->
- [x] #1 The maintainer's answer to question 1 is recorded, and the spec says it
- [x] #2 In the emulator neither the stock firmware, CrossPoint nor CrossInk changes the other slot, with a font or an update, and each starts and sleeps as before
- [x] #3 install, add, remove, update, restore and check work with the flag, also on a reader with the table from before
- [x] #4 The guide says how a firmware is updated then
- [x] #5 After a refused update it is written down what otadata holds, and the next two starts go to the firmware that ran
- [x] #6 A cut at each write leaves a reader that starts, except a cut inside the table. That one is mended over USB: by the same command, or by the backup after setup
<!-- AC:END -->

## Implementation Plan

<!-- SECTION:PLAN:BEGIN -->
One table change for ISW-111 and this, in one pull request, because both change the same bytes.

1. installer/core: Partition gets the flag readonly. table::parse reads it, table::build writes it. The table of the profile gives littlefs the type 0x83.
2. layout() knows as ours: the table of the profile, and that with 0x82, each with and without the flag on both slots. Any other mix is not ours.
3. Which table is written follows from how many firmwares there are after the command: two, then with the flag; one, then without. install, add, setup and remove go through the one place that builds it. add writes the table last, after the new firmware is whole, so a cut before it leaves two firmwares that start and are not kept apart yet.
4. The table is one sector, so a cut at its write leaves none. That is so at each install already. Before this is built: see in the emulator what the loader does then, and whether it can start from what the record holds. If a cut there needs USB, the command says so before its yes.
5. A reader that has inkswitch keeps its table until its owner runs a command that writes one. check says plainly whether the slots are kept apart. What it prints needs the maintainer's yes.
6. An image says with which ESP-IDF it was built. One from before 5.2 does not keep to the flag, and the list before the yes says so.
7. menu/: putting a firmware back from the card has to write a slot with the flag on. Behind its switch, with back.py and put_back.py.
8. Emulator: Licorice, CrossPoint and CrossInk, each in both slots, before and after a refused write, and two starts more.

Updates from the card into the firmware's own slot are a task of their own after this.
<!-- SECTION:PLAN:END -->

## Implementation Notes

<!-- SECTION:NOTES:BEGIN -->
To settle before anything promises it:
- The flag holds a firmware only if its ESP-IDF knows it, and only through the partition functions. Try each firmware and version, and say no more than was seen.
- back.py and put_back.py with the flag: the menu app writes a slot too.
- Whether the loader and the table tool of ESP-IDF accept the flag on an app slot, with the line that says it.
- What a firmware does after the refusal: otadata, the next starts, and the stock firmware's note that its font has to come back.
- One new table for this and ISW-111, and one answer on readers that have inkswitch already.
- Principle IV of the constitution, and the promise about updates in the spec: a firmware could no longer update itself.

Way around for updates, to be worked out: the owner puts the new file on the card, and the menu app writes it into the slot of the same firmware, never into the other one. The menu app has the writing from the card already, behind a build switch (ISW-17). To find out: how it knows that the file is a newer version of that firmware, what a cut leaves, since the old version is overwritten, and what an owner does without a computer. A download over Wi-Fi goes straight into the slot, so it stays refused.

Second way around, from the maintainer's idea to use the card in place of the other slot. A live relay of the writes is not possible as far as is known (being checked): the firmware writes the flash with its own code, and reads a font through the flash's memory map. Turned around it may work: a checked copy of each firmware lies on the card. A firmware updates itself into the other slot as usual, and at the next power-on the menu writes the displaced one from the card into the slot that was left. The menu app has that already, behind a build switch (ISW-17, docs/proofs/put-back-in-the-emulator.md). Then the slots stay writable only while such a copy is known to be good, and are read-only otherwise. Open: the stock firmware's system font stays in the other slot for good, so it does not fit this way.

What was read and tried so far is in docs/research/2026-12-30-keep-one-firmware-from-the-other.md. CrossPoint 2.1.0 and CrossInk 2.1.0 were tried with the flag too: both refuse their update from the card, and the other slot stays. New and not proven: the chip's own flash regions with a lock, set by the loader. That needs an ESP32-S3 to try.

To settle before step 3 of the plan is built:
- Which command gives the mark to a reader that has two firmwares already, and what it writes.
- What a cut at the sector of the table costs, now that add and remove would write it. The maintainer hears it before it is built.
- Proposals for the maintainer: the sentence of the spec, principle IV, and plan.md of 001, which calls the table 'as shipped'.
- How the menu app writes a slot that has the mark. It stays behind its switch, and is in no build that an owner gets before the maintainer says so.
- What an owner reads: these firmwares in these versions, tried in an emulator. check says that the slots are kept apart for firmwares that keep to the mark, and never 'protected'. Not verified on a reader yet.

Step 4, eink-qemu 0.12.2, 6 s on the reader's clock each, the loader of an older build of main: with the whole table the menu came up. With the sector erased, and with only its first 40 bytes, the loader restarted about 1200 times and nothing started. So a cut at the table needs USB and the backup, as it does at an install today.
The plan is made more exact by this:
- The loader mends nothing. The command says before its yes that a cut there needs USB, and its second run goes on.
- The table is written only when it differs. So add writes it once, when the second firmware comes, and not when one of two is replaced.
- A reader keeps the type of the small partition that it has, 0x82 or 0x83. Only an install changes it.
- Four tables, as long as the older name of the small partition (ISW-100) is not one of ours.
- The ESP-IDF version of an image gives three answers: 5.2 or later, older, not readable. The last one is told as not known.
- A test for one firmware whose own update filled the empty slot: two versions of it, without the mark.
- For each of the three firmwares also a deep sleep and the wake with the mark.

Steps 1 and 2 are built: the rules read and write the mark, and know the four tables. An installation writes 0x83. No command writes the mark yet, and what check prints is unchanged.

Built. Evidence, eink-qemu 0.12.2, no reader:
- Criterion 2: docs/research/2026-12-30-keep-one-firmware-from-the-other.md. The update from the card with CrossPoint 2.1.0, CrossInk 2.1.0 and XT Licorice 26102901, each in both slots, each with a control. The system font was tried in the stock firmware alone, from slot 2. Whether CrossPoint and CrossInk write a font into a slot was not looked at, so the criterion stays open.
- Criterion 3: the tests of installer/, and chip.py through the real esptool, 174 of 174 at afadc28. Both have readers with the table from before.
- Criterion 4: install, add, setup, remove and update.py, each write and cuts inside each. A cut inside the table leaves a reader that does not start. The same command mends it over USB: chip.py, table_cut, with an addition and with an update. So the criterion is not met as it is written, and stays open for the maintainer's word on that cost.
- Criterion 5: docs/updates.md. Criterion 6: the same research note. otadata is as it was, and two starts and a wake go to the firmware that ran.

What a reader with two firmwares from before gets: `update` writes the mark also when its build is there already.

Proposed, for the maintainer's yes:
- specs/001-boot-menu/spec.md, FR-014, a sentence at its end: "With two firmwares on the reader, both slots MUST be marked as read-only, so that a firmware's own update is refused, and `add` brings the new version."
- specs/001-boot-menu/plan.md, under "Why updates are handled this way", "No fixed table keeps two self-updating firmwares apart" becomes "No fixed table lets two firmwares update themselves side by side". Behind it: "So the table marks both slots as read-only once there are two." The order of `add` gets a step 4, the table with the mark, only if it is not there yet, and a cut there needs USB.
- specs/001-boot-menu/contracts/installer-cli.md: the rows install, add, setup and update say that two firmwares get the mark, that the table is written last for it, and what a cut there needs. In the row add "The loader, the table, the menu app, ..." loses the table.
- A decision that replaces decision-2, "Let a hosted firmware update itself, and put the displaced firmware back afterwards", for a reader with two firmwares.
- The constitution, principle IV: no change needed as it reads. It says what holds where inkswitch cannot prevent the loss.
- The words that add, setup, install and update print before their yes.

Changed after the first look at the pull request:
- One firmware in two versions is no second one. install, update and a set-up that keeps both leave the slots open then. By what the images say, not by the names in the menu. Where they say nothing, the slots are marked. A version that the owner adds beside another one is marked too.
- A cut in the table, by how much of it is there: the research note has it. No firmware starts in any of the cases, so the words say that.
- setup does not go on after a cut in the table, as before. It names the way back, and chip.py shows that restore brings the reader back as it was.
- By the source, CrossPoint 2.1.0 has no font in a slot, and none was found for CrossInk 2.1.0. Not tried.
- 5.2-dev counts as not known, because the flag came during it.
Open: check does not say whether the slots are marked. Its words are the maintainer's.

Second correction:
- install, update and a set-up that keeps both say how the slots were judged: one firmware in two versions and open, or marked because an image does not say its name.
- Every pair of the real images of CrossPoint 2.1.0, a nightly build of it, CrossInk 2.1.0 and Licorice: two different firmwares are marked, two versions of one stay open. The research note has the table.
- A search of the whole source of CrossPoint 2.1.0 and CrossInk 2.1.0 found no write into a slot but those of their updates.

Settled on 2026-12-30 by the maintainer: the lock with its cost, the exception for one firmware in two versions, the sentence of FR-014, and the words of the commands. decision-26 replaces decision-2. The old criterion 4 asked for a reader that starts after every cut. It is now worded with the exception of the table, whose cost the maintainer accepted.
Evidence:
- Updates from the card: the research note, all three firmwares in both slots. Fonts: Licorice was tried. In the source of CrossPoint 2.1.0 and CrossInk 2.1.0 nothing writes a font into a slot, so there is nothing to try.
- Cuts: the emulator scripts at each write, and chip.py whole at f6df888, 184 of 184. It mends a cut in the table after add and update by the same command, and after setup by restore.
Not tried: a reader, an update over Wi-Fi. ISW-120 tells the owner in the menu why an update is refused.
<!-- SECTION:NOTES:END -->

## Questions & answers

<!-- SECTION:QUESTIONS:BEGIN -->
### Q1

Asked 2026-12-30T10:29:22Z

> When should the two slots be read-only for the firmwares? (a) Once two firmwares are on the reader. With one firmware and an empty slot, its own update works as before, into the empty slot. (b) Always. (c) Never, and only a warning. Recommended: (a). With (a) and (b) an update from inside a firmware is refused, and the owner updates with inkswitch add. With (a), add sets the flag and remove takes it away, so both write the table.

Answered 2026-12-30T10:32:06Z

> (a), by the maintainer on 2026-12-30: yes, once two firmwares are on the reader. And find ways around it for updates, so that a firmware still gets new versions without breaking itself or the other one.
<!-- SECTION:QUESTIONS:END -->
