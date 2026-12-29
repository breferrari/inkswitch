# The boot menu in an emulator

Tasks ISW-16, ISW-15, ISW-32, ISW-31, ISW-36 and ISW-34, done on 2026-12-28. No reader was used, so nothing here is a claim about one (principle VI).

## What it was run with

eink-qemu 0.12.2, as in [P6](p6-emulator.md), and ESP-IDF v5.5.5. The menu app is 218,368 bytes of its 253,952.

## What was seen

[`keys.py`](../../tests/emulator/keys.py) has 40 cases, all as expected. All but the one for the shortest press read otadata and the record back from the flash, and compare every other partition with what it was before. The log of a case that fails is kept in `tests/emulator/build/failed/`.

- **A choice** in both directions starts the other firmware, and it starts again after its own restart and after a sleep. Only otadata and the record are written. To start the one used last writes nothing.
- **A damaged image** is refused before anything is written, and the menu says so. Then the one used last starts.
- **A new image in a slot** gets the name of the firmware that ran before, with its own version, or no version. Never the old one.
- **A firmware that crashes at every start** leads to the menu at the fourth start, and the menu says so. Two crashes, a restart that was wanted, and two more do not. Nor does a crash after 61 seconds.
- **A firmware that keeps a value in the register** that the loader counts in finds it again after a restart, a sleep and four crashes. The menu does not open then.
- **An update on trial** starts for the first time also when Reset opened the menu before it. Confirmed, it stays. Not confirmed, the other slot starts next. After Reset in the middle of it the old version starts by itself, and the update if the owner chooses it. A choice in the menu is never on trial.
- **An update that overwrote the other firmware** is noticed, and the menu names the firmware that is gone.
- **The shortest press:** the menu saw each of five that lasted 42 ms or a little more, and none of five below 18 ms. That is on the emulated clock.
- **A key that is stuck** does not keep the menu from starting the one used last.
- **With nothing to start,** the menu app sleeps after 5 minutes. Power wakes the reader into the menu.
- **With good images and no slot named by otadata,** the menu says "Choose what to start." and nothing starts by itself. The first slot that has an image is marked, and none is "last used". Power on a row writes otadata as any choice does.
- **After an update that did not confirm itself,** the menu names the firmware that starts instead, if there is one.
- **An update that was undone while the menu was not open** is told at the next opening, once: "An update was undone." and which firmware starts again. A firmware that goes back by its own call gets a sentence of its own. If the firmware from before keeps crashing, that is said first, and the update at the opening after it. If the update was written over the other firmware, the first opening says that it was undone, and the next one what was overwritten.
- **An update that the owner tries once more,** and that is undone again, is told again.
- **An update that was undone before the install** is not told, also when the menu writes the record for another reason.
- **The picture** is the same on UC8279, UC8179 and SSD1677. The emulator has the SSD1677 only on its X4 Classic, which has the same chip and other pins.

## A finger

ISW-49, on 2026-12-29. The menu app is 277,424 bytes with it, 18,352 more than without, and its partition has 516,096. `keys.py` has 60 cases now, all as expected.

- **A tap on a firmware starts it,** also after a key moved the mark. It counts when the finger is lifted.
- **Nothing starts** after a tap beside the rows or on an empty slot, a slide from one row to the other, or a finger that stays for more than a second. The 30 seconds go on.
- **A finger that was there when the menu opened** counts for nothing.
- **Without a picture of the rows** a tap does nothing: with a panel that hangs from the start, and with one that hangs after a key.
- **Without a touch chip,** on the X4 Classic, the log says so and the keys do all of it.
- **CrossPoint 2.1.0, started by a tap, takes its own taps:** it opens a book with them, from each slot. After its sleep and a reset the menu takes a tap again. That is a course of [`released.py`](../../tests/emulator/released.py).

The pins, the start of the chip and its registers are from [freeink-sdk at 96fae03](https://github.com/Free-Ink/freeink-sdk/tree/96fae03/libs/hardware). The menu writes one thing to the chip, the zero that says a report was read. It resets the chip only if it does not answer. When a firmware starts, the chip loses its power until the firmware gives it, and in the menu app's sleep its power is held off, as the SDK does. A tap works after that sleep too.

Not tried: the chip at its other address, 0x14, which the emulator cannot have. That a reader's chip counts from the corner that the emulator's does: the SDK says so for this reader, and if it were turned, a tap would land beside its row. That the chip answers on a reader: the SDK says that it needs the power latch, GPIO 1, high too, which the menu drives for the panel before this. A chip that stops answering later. How the chip of a reader reports a finger that lies still. What the reader uses in the menu app's sleep.

## Two released firmwares

| Firmware | Slot | SHA-256 of the file, first 8 digits | What came up |
|---|---|---|---|
| CrossPoint 2.1.0 | app0 | `e815cb53` | Its home screen |
| HA Paper 0.3.1 | app1 | `ed1b4961` | Its first setup screen |

Both were started from the menu, and neither slot was changed. The version of CrossPoint was found by the rule in `profiles/firmwares.txt`. Left alone at that screen for 50 seconds, more on the emulated clock, neither restarted itself.

## What it cannot show

- Whether a released firmware confirms its own update. One that is built for rollback, never confirms, and runs today under a loader without rollback would have each update undone at its second start. This is the first thing to look at on a reader.
- Pins that a firmware holds for its sleep. The menu app releases them first, as freeink-sdk does.
- How soon a real panel says that a refresh has begun. The SDK allows one tick on a UC panel, where the code before it waited up to 100 ms. If that is too short on a reader, the next picture is sent before the last one is done: look for one that is missing or half drawn.
- How any of this looks on a real panel, and how long it takes there.
- The shortest press that the menu sees on a reader, and whether a quick second press is lost there. The menu takes a key as up after 60 ms: that is ISW-9.
- Which level the keys have on a reader, and whether Power wakes it from the menu app's sleep.
- What a real panel answers. An SSD1677 is concluded from silence, and a broken line, a wrong pin or a panel that is not there is silent too. Then the menu app sends the whole drawing sequence of an SSD1677 to whatever is there. So at the first try on a reader, read the line `menu: panel` in the log before believing the picture.
- Each undone update. The menu tells by its sequence in otadata and by the image in its slot. So the same file that is undone twice, with no opening of the menu in between, is told once, and so are two images without a hash. An image that comes into that slot without a new entry, over the cable or from a download that was cut late, brings the sentence of an old one once more. An entry that a firmware erases, or that `add` or `remove` finds before the menu has told of it, is not told. Nor is one that had to wait because the firmware from before keeps crashing, if the owner then chooses the other firmware: the choice takes the place of its entry.
- A cut while the record is written after the message. The older record stays then, as after any cut of that write, and the message comes once more. This follows from the two sectors and was not run.
- A reset by a watchdog. A firmware that hangs with interrupts off was not reset in 25 seconds. The rules for it are tested on a computer only.
- Whether a reader keeps the register with the count over a crash, whether it is 0 after a power-on, as ESP-IDF's header says, and whether a hosted firmware uses it.
- Which slow clock a firmware uses on a reader. With a 32 kHz crystal the 60 seconds for a crash become about four minutes.
- An update by one of the two firmwares, or its sleep: that is ISW-26.
