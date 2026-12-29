# The emulator that stood still

Task ISW-76, 2026-12-29. Three times that day the emulator stood still in a script, and went on when it was asked for its clock. **It could not be made to happen again** in 12,000 starts, so the cause is not known. There is a suspect in QEMU's own tracker. This is about the emulator alone, and says nothing about a reader.

## What had been seen

| Script | Its clock stood at | What the menu app did |
|---|---|---|
| back.py, one repeat of 2,399 | 0.37 s | Not looked at |
| put_back.py, "a chip too low" | 4.60 s | It checked a file on the card |
| put_back.py, "the name, write, cut" | 6.24 s | It wrote a firmware from the card |

One of the 404 cuts of back.py stopped too, before the scripts read the clock, so whether it was the same is not known. Both scripts give the emulator a card. The other scripts did not show it.

## How it was looked for

eink-qemu 0.12.2, which calls itself QEMU 11.1.2, on an Apple silicon Mac. Machine `x4pro`, with `-icount shift=0,sleep=off`, a monitor and a `-qtest` socket as `emulator.py` gives them. A script read the log files alone and asked the emulator nothing.

Set before the counted starts: it **stood still** if its log got no line for 20 s on the computer's clock, and its process used less than 1 s of processor time in them. More than that is slow, and not still. An emulator that was stopped by hand was found so. The load was 12 processes that calculate and write to the disk.

| Firmware | Emulators at once | How much | Stood still | Longest wait for a line |
|---|---|---|---|---|
| Silent for 10 s with a look at a key every 10 ms, then one line and a restart | 10 | 3,000 starts | 0 | 5.4 s |
| The same, beside the load | 10 | 3,000 starts | 0 | 1.5 s |
| The menu app of back.py, writing a firmware from a card | 10 | 3,000 starts | 0 | 2.2 s |
| The same, beside the load | 10 | 3,000 starts | 0 | 5.2 s |
| One line each second | 10 | 5 minutes | 0 | 0.2 s |
| The same, beside the load | 10 | 5 minutes | 0 | 0.4 s |
| One line each second, without `-icount` | 10 | 5 minutes | 0 | 1.0 s |
| The same, beside the load | 10 | 5 minutes | 0 | 1.0 s |

With `sleep=off` the reader's clock runs faster than the computer's: the fifth row is 6,502 to 6,831 lines for each emulator, so almost two hours on each one's clock.

So these are ruled out as enough by themselves: a long wait, many starts, a busy computer, and a card that is read while the flash is written. What the scripts that met it also do, and this count did not: they press keys, and ask for the clock in between.

## The suspect

[QEMU's issue 4914](https://gitlab.com/qemu-project/qemu/-/work_items/4914), open when it was read on 2026-12-29, describes a wake-up of QEMU's main loop that gets lost. The emulated chip reads or writes a disk, and waits for it, just while the main loop is being woken. The main loop then sleeps on until something else wakes it. It was reported for another machine, on Linux, without `-icount`, and on a busy computer.

What fits, by the source of 0.12.2:

- [The emulated card](https://github.com/serialx/eink-qemu/blob/0.12.2/hw/sd/sd.c) is read and written in that way, with `blk_pread` and `blk_pwrite`. The emulated flash is written in another, with `blk_aio_pwritev`.
- With `sleep=off`, the clock of an idle chip goes on only when the main loop comes round ([icount-common.c](https://github.com/qemu/qemu/blob/v11.1.2/accel/tcg/icount-common.c), `icount_start_warp_timer`).
- A question to the monitor or to `-qtest` wakes the main loop. That is what set it going again.

What does not fit so well: an idle chip wakes the main loop again each time it goes idle, which should make up for one that was lost. And no emulator was caught while it stood, so nobody has seen where its threads were.

## What follows

- **The scripts stay as they are.** Every stop came in a wait from before ISW-73, which read the log alone and asked for the clock only once its time was over. Since then each wait asks about 20 times a second. A question is what set it going, and no stop was seen since. That this prevents one was not shown.
- **chip.py stays as it is,** because nothing showed that it can meet this. That it cannot is not shown. It starts the emulator without `-icount` and without a card, so by the source it has neither part of the suspect. The count without `-icount` found nothing. That one was with a running firmware, and not in download mode, where chip.py has the chip.
- **If it stands still again:** take a sample of its threads before anything asks it something, with `sample <process id>` on a Mac. To look for it once more, run the real back.py many times, with a watcher that takes the sample and asks nothing. At the one stop in 2,399 repeats, 6,000 starts would have shown two or three. They showed none, which points weakly to the keys or the questions.

The firmwares and the scripts of this count are not in the repository.
