#!/usr/bin/env python3
"""Presses the reader's buttons in the boot menu, in an emulator, and checks what starts, what is written and what is shown.

Build what run.py needs, and the menu app twice more, for the reader with the third kind of panel, and for a panel that hangs while Left is held:

    idf.py -C menu -B menu/build/x4c -DISW_BOARD=$PWD/tests/emulator/x4c.h app
    idf.py -C menu -B menu/build/hangs -DISW_BOARD=$PWD/tests/emulator/hangs.h app

Then: tests/emulator/keys.py --qemu <path to qemu-system-xtensa of eink-qemu>

With --reader x4c it goes through the same on an X4C, without the fingers, and presses the keys below its screen too:

    idf.py -C menu -B menu/build/xteink-x4c -DISW_READER=xteink-x4c app
    idf.py -C menu -B menu/build/xteink-x4c/hangs -DISW_READER=xteink-x4c -DISW_BOARD=$PWD/tests/emulator/hangs.h app

The pictures are compared with menu.png, moved.png, undone.png, again.png and back.png beside this file. --save writes them anew: look at them then.
"""
import argparse
import concurrent.futures
import pathlib
import re
import struct
import sys
import tempfile
import time
import zlib

import flash
from emulator import FAILED, FOR_EVER, LIMIT, TICKS, Emulator, WithClock, ends, keep_log, png, said
from flash import described, record
from run import NOT_CHOSEN, SOFTWARE, WAKE, three_starts

HERE = pathlib.Path(__file__).parent


ONE, TWO = ("First firmware", "2.1.0", "one"), ("Second firmware", "0.3.1", "two")
BOTH = ("one", "two")


UNDONE = "menu: an update was undone, app0 starts"
WENT_BACK = "menu: a firmware went back, app0 starts"
SHORTEST = "the shortest press that the menu sees"
STARTED = "test app: name="  # each start of a firmware says it
KEPT = "test app: its own value is still in the register"


def apps(slot, last, first=1):
    """The lines of its starts from the first number to the last."""
    return [app(slot, start) for start in range(first, last + 1)]


def app(slot, start):
    """The line of the test app in this slot, at its start with this number."""
    return f"test app: name=isw_test_{BOTH[slot]} partition=app{slot} start={start} *"


HANGS = "the panel hangs"
FIRST, SECOND, BETWEEN = "200,195", "300,330", "240,260"

# name: machine, slot of otadata, images, damaged, record, steps, what is written, and the choice in the record.
# In round brackets is a finger: a tap, after a "+" one that comes down or moves and stays, "-" lifts it, and "wait" is a little
# more than a second.
# Then, if anything, what the test app does at each of its starts, and the state of otadata's entry in the end.
# A step is a line to wait for, a key or a reset in brackets, a picture in angle brackets, after a "!" what was not said, or
# after a "1x " what was said once. A firmware that starts before the line that is waited for is a fault.
CASES = {
    "choose the second": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "[power]", "menu: start app1"] + three_starts("two", "app1"),
        ("otadata", "iswrec"), 1),
    "choose the first": (
        "x4pro", 1, BOTH, (), record(1, ONE, TWO),
        ["menu: ready", "[up]", "menu: at 0", "[power]", "menu: start app0"] + three_starts("one", "app0"),
        ("otadata", "iswrec"), 0),
    "choose the one used last": (
        "x4pro", 1, BOTH, (), record(1, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app1"] + three_starts("two", "app1"), (), 1),
    "choose without a record": (
        "x4pro", None, BOTH, (), b"",
        [f"menu: {NOT_CHOSEN}", "menu: ready", "[down]", "menu: at 1", "[power]", "menu: start app1", f"loader {SOFTWARE}"],
        ("otadata", "iswrec"), 1),
    "tap the second": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", f"({SECOND})", f"menu: tap at {SECOND}", "menu: start app1"] + three_starts("two", "app1"),
        ("otadata", "iswrec"), 1),
    "tap the first, which is used last": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", f"({FIRST})", "menu: start app0"] + three_starts("one", "app0"), (), 0),
    "tap the first after a key": (
        "x4pro", 1, BOTH, (), record(1, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 0", "[down]", "menu: at 1", f"({FIRST})", "menu: start app0"]
        + three_starts("one", "app0"), ("otadata", "iswrec"), 0),
    "what is no tap on a firmware": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", f"({BETWEEN})", f"menu: tap at {BETWEEN}", f"(+{SECOND})", f"(+{FIRST})", "(-)", f"(+{SECOND})", "(wait)",
         "(-)", "(300,600)", "menu: tap at 300,600", f"1x menu: tap at {BETWEEN}", f"!menu: tap at {SECOND}",
         f"!menu: tap at {FIRST}", "!menu: start", "menu: start app0", f"loader {SOFTWARE}"], (), 0),
    "a finger that was there first": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["inkswitch boot menu", f"(+{SECOND})", "menu: ready", "(-)", "(wait)", "!menu: tap", "menu: start app0",
         f"loader {SOFTWARE}"], (), 0),
    "tap an empty slot": (
        "x4pro", 0, ("one", None), (), record(0, ONE, ("", "", None)),
        ["menu: ready", f"({SECOND})", f"menu: tap at {SECOND}", "(wait)", "!menu: start", "menu: start app0"], (), 0),
    "tap a damaged one": (
        "x4pro", 0, BOTH, ("app1",), record(0, ONE, TWO),
        ["menu: ready", f"({SECOND})", "menu: app1 cannot start", "menu: at 0", f"({FIRST})", "menu: start app0"], (), 0),
    # The X4 Classic has none.
    "no touch chip answers": (
        "x4c,panel=ssd1677", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: shown", "menu: no touch chip answers", "menu: ready", "[down]", "menu: at 1", "[power]", "menu: start app1",
         app(1, 1)], ("otadata", "iswrec"), 1),
    "a tap after the sleep of the menu": (
        "x4pro", None, BOTH, (), b"",
        ["menu: ready", "menu: sleep", "[power]", f"loader {WAKE}", "menu: ready", f"({SECOND})", "menu: start app1", app(1, 1)],
        ("otadata", "iswrec"), 1),
    "walk away after a key": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "menu: start app0"], (), 0),
    "choose a damaged one": (
        "x4pro", 0, BOTH, ("app1",), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "[power]", "menu: app1 cannot start", "menu: at 0", "menu: start app0"], (), 0),
    "one firmware": (
        "x4pro", 0, ("one", None), (), record(0, ONE, ("", "", None)),
        ["menu: ready", "[down]", "menu: at 0", "[power]", "menu: start app0"], (), 0),
    "Power is stuck": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["inkswitch boot menu", "[+power]", "menu: shown", "menu: ready", "menu: start app0", f"loader {SOFTWARE}"], (), 0),
    "nothing to start, and Power wakes the reader": (
        "x4pro", None, (None, None), (), b"",
        ["menu: nothing to start", "menu: ready", "menu: sleep", "[power]", f"loader {WAKE}", "menu: ready"], (), None),
    "a new image, with a version": (
        "x4pro", 1, BOTH, (), record(0, ONE, ("Second firmware", "old", "one")),
        [f'menu: app1 is "First firmware" "{described("two")}"', 'menu: "Second firmware" was overwritten', "menu: ready", "menu: start app1"], ("iswrec",), 1),
    "a new image, without a version": (
        "x4pro", 0, BOTH, (), record(0, ("CrossPoint", "2.1.0", "one"), ("Second firmware", "old", None)),
        ['menu: app1 is "CrossPoint" ""', "menu: ready", "menu: start app0"], ("iswrec",), 0),
    "Left is stuck": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["inkswitch boot menu", "[+up]", "menu: shown", "menu: ready", "menu: start app0", "!menu: at"], (), 0),
    "a crash at every start": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), app(0, 2), app(0, 3), "menu: app0 keeps crashing", "menu: ready",
         "[power]", "menu: start app1", app(1, 1), app(1, 2), app(1, 3), "menu: app1 keeps crashing"],
        ("otadata", "iswrec"), 1, "crash crash crash"),
    # A wake does not read the whole image again. Every other start does.
    "an image is damaged in the sleep, and restarts after it": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), f"loader {WAKE}", app(0, 2), f"loader {SOFTWARE}", "inkswitch boot menu",
         "menu: app0 does not start"], ("app0",), 0, "damage restart done"),
    "an image is damaged in the sleep, and crashes after it": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), f"loader {WAKE}", app(0, 2), f"loader {SOFTWARE}", "inkswitch boot menu",
         "menu: app0 does not start"], ("app0",), 0, "damage crash done"),
    "the same with an empty register": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), f"loader {WAKE}", "inkswitch boot menu", "menu: app0 does not start"],
        ("app0",), 0, "forget done"),
    "an update that sleeps before it is confirmed is undone": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), "test app: updated", "test app: name=isw_test_one partition=app1 start=2 *",
         f"loader {WAKE}", app(0, 3), "test app: done"], ("otadata", "app1"), 0, "try sleep done"),
    "a sleep between crashes begins the count anew": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", *apps(0, 6), "test app: done",
         "1x inkswitch boot menu"], (), 0, "crash crash sleep crash crash done"),
    "two crashes, a restart, and two more": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", *apps(0, 6), "test app: done", "!keeps crashing"], (), 0,
        "crash crash restart crash crash done"),
    "a crash after a minute does not count": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", *apps(0, 5), "test app: done", "!keeps crashing"], (), 0, "crash crash late crash done"),
    "a firmware that uses the loader's register": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", *apps(0, 2), KEPT, app(0, 3), KEPT, *apps(0, 7, 4), KEPT, "test app: done",
         "!keeps crashing"], (), 0, "keep sleep crash crash crash crash done"),
    "a choice is not on trial": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "[power]", *apps(1, 3), "test app: done", "[reset]", "menu: ready",
         "[power]", "menu: start app1"], ("otadata", "iswrec"), 1, "restart restart done", flash.UNDEFINED),
    "Reset right after an update, which then works": (
        "x4pro", (1, flash.NEW), BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app1", app(1, 1), app(1, 2), "test app: done"],
        ("otadata", "iswrec"), 1, "confirm done", flash.VALID),
    "an update that is not confirmed": (
        "x4pro", (1, flash.NEW), BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app1", app(1, 1), app(0, 2), "test app: done", "[reset]",
         "menu: ready", "[power]", "menu: start app0", f"loader {SOFTWARE}"], ("otadata", "iswrec"), 0, "restart done"),
    "Reset in an update that is not confirmed": (
        "x4pro", (1, flash.PENDING), BOTH, (), record(0, ONE, TWO),
        ["menu: the update in app1 is not confirmed, app0 starts", "menu: ready", "<undone>", "menu: start app0", app(0, 1),
         "test app: done"],
        ("otadata",), 0, "done"),
    "the same, and the owner chooses the update": (
        "x4pro", (1, flash.PENDING), BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[down]", "menu: at 1", "[power]", "menu: start app1", app(1, 1), app(1, 2), "test app: done"],
        ("otadata", "iswrec"), 1, "confirm done", flash.VALID),
    "the update that is not confirmed is the only entry": (
        "x4pro", flash.entry(2, flash.PENDING), BOTH, (), record(0, ONE, TWO),
        ["menu: the update in app1 is not confirmed", "menu: ready", "!nothing to start", "[power]", "menu: start app0",
         app(0, 1), "test app: done"], ("otadata",), 0, "done"),
    "a damaged update that never ran, and the owner chooses the other one": (
        "x4pro", (1, flash.NEW), BOTH, ("app1",), record(0, ONE, TWO),
        ["menu: ready", "[up]", "menu: at 0", "[power]", "menu: start app0", app(0, 1), "test app: done"],
        ("otadata",), 0, "done", flash.UNDEFINED),
    "a damaged update that was tried, and the owner chooses the other one": (
        "x4pro", (1, flash.PENDING), BOTH, ("app1",), record(0, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app0", app(0, 1), "test app: done"],
        ("otadata",), 0, "done", flash.UNDEFINED),
    "an update is undone, and the owner hears of it once": (
        "x4pro", (1, flash.NEW), BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app1", app(1, 1), app(0, 2), "test app: done", "[reset]",
         UNDONE, "menu: ready", "<again>", "[reset]", "menu: ready", f"1x {UNDONE}", "[power]", "menu: start app0",
         f"loader {SOFTWARE}"], ("otadata", "iswrec"), 0, "restart done"),
    "an update that is tried again is undone again": (
        "x4pro", (1, flash.PENDING), BOTH, (), record(0, ONE, TWO),
        ["menu: the update in app1 is not confirmed, app0 starts", "menu: ready", "[down]", "menu: at 1", "[power]",
         app(1, 1), app(0, 2), "test app: done", "[reset]", UNDONE, "menu: ready", "[power]", "menu: start app0",
         f"loader {SOFTWARE}"], ("otadata", "iswrec"), 0, "restart done"),
    "an update is undone, and the firmware from before crashes": (
        "x4pro", (1, flash.NEW), BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app1", app(1, 1), app(0, 2), app(0, 3), app(0, 4),
         "menu: app0 keeps crashing", "menu: ready", f"!{UNDONE}", "[reset]", UNDONE, "menu: ready", "[power]",
         "menu: start app0", f"loader {SOFTWARE}"], ("otadata", "iswrec"), 0, "restart crash crash crash"),
    "an update over the other firmware is undone": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), "test app: updated", "test app: name=isw_test_one partition=app1 start=2 *",
         app(0, 3), "test app: done", "[reset]", UNDONE, "menu: ready", "!was overwritten", "[reset]",
         'menu: "Second firmware" was overwritten', "menu: ready", f"1x {UNDONE}"],
        ("otadata", "app1", "iswrec"), 0, "try restart done"),
    "a firmware goes back by itself": (
        "x4pro", (1, flash.VALID), BOTH, (), record(1, ONE, TWO),
        ["menu: ready", "[power]", "menu: start app1", app(1, 1), app(0, 2), "test app: done", "[reset]", WENT_BACK,
         "menu: ready", "<back>", "[reset]", "menu: ready", f"1x {WENT_BACK}", "[power]", "menu: start app0",
         f"loader {SOFTWARE}"], ("otadata", "iswrec"), 0, "back done"),
    # A firmware hands over to the other one. "over" is ESP-IDF's function, "hand" writes otadata itself.
    "a firmware hands over with ESP-IDF's function": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), app(1, 2), f"loader {WAKE}", app(1, 3), "test app: done", "[reset]",
         "menu: ready", "!was overwritten", "!undone", "!went back", "[power]", "menu: start app1"],
        ("otadata", "iswrec"), 1, "over sleep done", flash.UNDEFINED),
    "a firmware hands over with an otadata of its own": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), app(1, 2), f"loader {WAKE}", app(1, 3), "test app: done", "[reset]",
         "menu: ready", "!was overwritten", "!undone", "!went back", "[power]", "menu: start app1"],
        ("otadata", "iswrec"), 1, "hand sleep done", flash.UNDEFINED),
    "a firmware in the second slot hands over with an otadata of its own": (
        "x4pro", 1, BOTH, (), record(1, ONE, TWO),
        ["menu: ready", "[power]", app(1, 1), app(0, 2), f"loader {WAKE}", app(0, 3), "test app: done", "[reset]",
         "menu: ready", "!was overwritten", "!undone", "!went back", "[power]", "menu: start app0"],
        ("otadata", "iswrec"), 0, "hand sleep done", flash.UNDEFINED),
    # The owner pressed a button for the other firmware, and has to end up somewhere.
    "a firmware hands over to one that is damaged": (
        "x4pro", 0, BOTH, ("app1",), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), f"loader {SOFTWARE}", "inkswitch boot menu",
         "menu: app1 does not start", "menu: ready"], ("otadata",), None, "hand"),
    "a firmware hands over to an empty slot": (
        "x4pro", 0, ("one", None), (), record(0, ONE, ("", "", None)),
        ["menu: ready", "[power]", app(0, 1), f"loader {SOFTWARE}", "inkswitch boot menu", "menu: ready"],
        ("otadata",), None, "hand"),
    "a firmware hands over as an update, and the other one does not confirm it": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), app(1, 2), f"loader {WAKE}", app(0, 3), "test app: done", "[reset]", UNDONE, "menu: ready",
         "[power]", f"loader {SOFTWARE}"], ("otadata", "iswrec"), 0, "unsure sleep done"),
    # The menu app uses the memory in which the test app counts, so that one begins at 1 again.
    "a firmware names the menu": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), f"loader {SOFTWARE}", "inkswitch boot menu", f"menu: {NOT_CHOSEN}", "menu: ready",
         "[down]", "menu: at 1", "[power]", "menu: start app1", app(1, 1)], ("otadata", "iswrec"), 1, "menu"),
    # Then otadata is empty, and nothing starts by itself until the owner chooses.
    "a firmware names the menu, and nobody is there": (
        "x4pro", 0, BOTH, (), record(0, ONE, TWO),
        ["menu: ready", "[power]", app(0, 1), "inkswitch boot menu", f"menu: {NOT_CHOSEN}", "menu: ready", "menu: sleep",
         "[power]", f"loader {WAKE}", f"menu: {NOT_CHOSEN}", "menu: ready"], ("otadata",), None, "menu done"),
    "an update that was undone before the install is no news": (
        "x4pro", (1, flash.ABORTED), BOTH, (), record(0, ONE, TWO, told=(0xFFFFFFFF, 4)),
        ["menu: ready", f"!{UNDONE}", "menu: start app0", f"loader {SOFTWARE}"], (), 0),
    "the same, and the record has no version yet": (
        "x4pro", (1, flash.ABORTED), BOTH, (), record(0, ONE, ("Second firmware", "", "two"), told=(0xFFFFFFFF, 4)),
        ["menu: ready", f"!{UNDONE}", "[reset]", "menu: ready", f"!{UNDONE}", "menu: start app0", f"loader {SOFTWARE}"],
        ("iswrec",), 0),
    "the same file is tried again, and the menu opens during its trial": (
        "x4pro", (1, flash.PENDING), BOTH, (), record(0, ONE, TWO, told=(0xFFFFFFFF, 4)),
        ["menu: the update in app1 is not confirmed, app0 starts", "menu: ready", "[power]", "menu: start app0", app(0, 1),
         "test app: done", "[reset]", UNDONE, "menu: ready", "menu: start app0", f"loader {SOFTWARE}"],
        ("otadata", "iswrec"), 0, "done"),
    "the same file is tried again and works, and goes back later": (
        "x4pro", (1, flash.VALID), BOTH, (), record(1, ONE, TWO, told=(0xFFFFFFFF, 4)),
        ["menu: ready", "[power]", "menu: start app1", app(1, 1), app(0, 2), "test app: done", "[reset]", WENT_BACK,
         "menu: ready", "[power]", "menu: start app0", f"loader {SOFTWARE}"], ("otadata", "iswrec"), 0, "back done"),
    "another image was undone with the same sequence": (
        "x4pro", (1, flash.ABORTED), BOTH, (), record(0, ONE, ("First firmware", "old", None), told=(0xFFFFFFFF, 4)),
        [UNDONE, "menu: ready", "menu: start app0", f"loader {SOFTWARE}"], ("iswrec",), 0),
    "an update was undone, and there is no record": (
        "x4pro", (1, flash.ABORTED), BOTH, (), b"",
        ["menu: an update was undone, and there is no record to keep that", "menu: ready", f"!{UNDONE}",
         "menu: start app0", f"loader {SOFTWARE}"], (), 0),
    "otadata is empty, and there is a record": (
        "x4pro", None, BOTH, (), record(1, ONE, TWO),
        [f"menu: {NOT_CHOSEN}", "menu: ready", "[power]", "menu: start app0", app(0, 1), "test app: done"],
        ("otadata", "iswrec"), 0, "done"),
    "the panel is a UC8279": ("x4pro,panel=uc8279-68", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: panel UC8279", "menu: ready", "<menu>", "[down]", "menu: at 1", "<moved>"], (), 0),
    "the panel is a UC8179": ("x4pro,panel=uc8179", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: panel UC8179", "menu: ready", "<menu>", "[down]", "menu: at 1", "<moved>"], (), 0),
    "the panel is an SSD1677": ("x4c,panel=ssd1677", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: panel SSD1677", "menu: ready", "<menu>", "[down]", "menu: at 1", "<moved>"], (), 0),
    f"{HANGS} from the start": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "inkswitch boot menu", "[+up]", "menu: the panel hangs", "menu: ready", "[power]", "!menu: start", "menu: start app0",
        f"loader {SOFTWARE}"], (), 0),
    f"{HANGS} from the start, and a finger": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "inkswitch boot menu", "[+up]", "menu: the panel hangs", "menu: ready", f"({SECOND})", "(wait)", "!menu: tap",
        "menu: start app0", f"loader {SOFTWARE}"], (), 0),
    f"{HANGS} after a key, and a finger": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: ready", "[+up]", "menu: the panel hangs", "menu: at 1", "[-up]", f"({SECOND})", f"menu: tap at {SECOND}",
        "(wait)", "!menu: start", "[power]", "menu: start app1", app(1, 1)], ("otadata", "iswrec"), 1),
    # The firmware used last is the broken one: the other has to be within reach.
    f"{HANGS} after three crashes and a key": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: ready", "[power]", app(0, 1), app(0, 2), app(0, 3), "menu: app0 keeps crashing", "menu: ready", "[+up]",
        "menu: the panel hangs", "menu: at 0", "[-up]", "[down]", "menu: at 1", "[power]", "menu: start app1", app(1, 1)],
        ("otadata", "iswrec"), 1, "crash crash crash"),
    f"{HANGS} after three crashes, from the start": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: ready", "[power]", app(0, 1), app(0, 2), app(0, 3), "menu: app0 keeps crashing", "[+up]",
        "menu: the panel hangs", "menu: ready", "[-up]", "menu: sleep", "1x menu: start", "[power]", f"loader {WAKE}",
        "menu: app0 keeps crashing", "menu: ready", "1x partition=app0 start=1 "], (), 0, "crash crash crash"),
    f"{HANGS} after a key": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: ready", "<menu>", "[+up]", "menu: the panel hangs", "menu: at 1", "[-up]", "[power]", "menu: start app1"]
        + three_starts("two", "app1"), ("otadata", "iswrec"), 1),
}

# The keys below the screen of a reader that has some.
BELOW = {
    "the keys below the screen move and select": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: ready", "[right]", "menu: at 1", "[left]", "menu: at 0", "[left]", "menu: at 1", "[confirm]",
        "menu: start app1"] + three_starts("two", "app1"), ("otadata", "iswrec"), 1),
    "Back does nothing": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "menu: ready", "[back]", "(wait)", "!menu: at", "!menu: start", "menu: start app0", f"loader {SOFTWARE}"], (), 0),
    # A stuck key counts for nothing, and the other one with the same job still does.
    "Left is stuck, and the one below the screen moves": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "inkswitch boot menu", "[+up]", "menu: ready", "!menu: at", "[left]", "menu: at 1", "(wait)", "1x menu: at", "[confirm]",
        "menu: start app1", app(1, 1)], ("otadata", "iswrec"), 1),
    "Power is stuck, and OK selects": ("x4pro", 0, BOTH, (), record(0, ONE, TWO), [
        "inkswitch boot menu", "[+power]", "menu: ready", "!menu: start", "[down]", "menu: at 1", "[confirm]", "menu: start app1",
        app(1, 1)], ("otadata", "iswrec"), 1),
}


def cases():
    """Those for the reader that is emulated, on its machine."""
    if flash.MACHINE == "x4pro":
        return CASES
    here = {}
    for name, (machine, *case) in {**CASES, **BELOW}.items():
        if flash.HAS_TOUCH or not any(re.match(r"\([-+\d]", step) for step in case[4]):
            here[name] = (re.sub("^x4pro", flash.MACHINE, machine), *case)
    return here


def follow(emulator, steps, limit, save):
    """The first thing that is not as the steps say, or None."""
    seen = 0
    for step in steps:
        if step == "[reset]":
            emulator.ask("system_reset")
        elif step.startswith("!"):
            if any(step[1:] in line for line in emulator.said()):
                return f"said: {step[1:]}"
        elif step.startswith("1x "):
            if (count := sum(step[3:] in line for line in emulator.said())) != 1:
                return f"said {count} times: {step[3:]}"
        elif step.startswith(("[+", "[-")):  # down until told otherwise, and up
            emulator.key(step[2:-1], step[1] == "+")
        elif step == "(wait)":
            emulator.wait(1.2)
        elif step.startswith("(+"):
            emulator.finger(step[2:-1])
        elif step == "(-)":
            emulator.finger("up")
        elif step.startswith("("):
            emulator.finger(step[1:-1])
            emulator.finger("up")
        elif step.startswith("["):
            emulator.press(step.strip("[]"))
        elif step.startswith("<"):
            name = step.strip("<>")
            picture = emulator.picture()
            if not picture or not any(picture[2]):
                return f"the screen is empty, and not {name}.png"
            if save:
                (HERE / f"{name}.png").write_bytes(png(picture))
            elif png(picture) != (HERE / f"{name}.png").read_bytes():
                emulator.base.with_suffix(f".{name}.png").write_bytes(png(picture))
                return f"the screen is not {name}.png"
        else:
            def found():
                lines = emulator.said()
                return [i for i in range(seen, len(lines)) if re.match(re.escape(step).replace(r"\*", ".*"), lines[i])]

            if not emulator.until(found, limit):
                return f"never said: {step}"
            here = found()[0]
            if passed := [line for line in emulator.said()[seen:here] if line.startswith(STARTED)]:
                return f"started before \"{step}\", and no step says so: {passed[0]}"
            seen = here + 1
    return None


def run_case(qemu, folder, name, limit, save):
    machine, slot, slots, damaged, kept, steps, written, chosen, *more = cases()[name]
    orders, state = (*more, None, None)[:2]
    menu = "menu for x4c" if not machine.startswith(flash.MACHINE) else "menu whose panel hangs" if name.startswith(HANGS) else "menu"
    content = flash.image(slot, slots, damaged, (kept,), menu=menu, **({"orders": orders} if orders else {}))
    began, wrong = time.monotonic(), None
    try:
        emulator = Emulator(qemu, folder, name, machine, content)
    except OSError as problem:
        return name, str(problem), "", time.monotonic() - began
    try:
        wrong = follow(emulator, steps, limit, save)
    except OSError as problem:
        wrong = str(problem)
    finally:
        emulator.end()
    after, log = emulator.flash.read_bytes(), emulator.text()
    changed = flash.changed(content, after)
    if not wrong and set(changed) != set(written):
        wrong = f"written: {sorted(changed)}, and not {sorted(written)}"
    if not wrong and chosen is not None:
        wrong = wrong_choice(after, chosen, bool(kept) or "iswrec" in written, state)
    return name, emulator.why(wrong), log, time.monotonic() - began


# In seconds. The menu looks every 20 ms, and takes a key that was down at two looks one after the other.
NEVER_SEEN, ALWAYS_SEEN = 0.018, 0.042


def shortest_press(qemu, folder, limit):
    """Taps for less than one look, and for a little more than two, five times each, on a clock no faster than a reader's.
    A tap counts by how long it was: at most, for one that must not be seen, and at least, for one that must."""
    name, began = SHORTEST, time.monotonic()
    emulator, wrong = WithClock(qemu, folder, name, flash.MACHINE, flash.image(0, BOTH, (), (record(0, ONE, TWO),))), None

    def moves():
        return sum(line.startswith("menu: at") for line in emulator.said())

    def tap(seconds):
        outside = emulator.ticks()
        emulator.key("down", True)
        inside = now = emulator.ticks()
        while now - inside < seconds * TICKS:
            now = emulator.ticks()
        emulator.key("down", False)
        return (now - inside) / TICKS, (emulator.ticks() - outside) / TICKS

    try:
        wrong = follow(emulator, ["menu: ready"], limit, False)
        short = long = 0
        while not wrong and (short < 5 or long < 5):
            if time.monotonic() - began > FOR_EVER:
                wrong = f"too busy a computer: {short} short and {long} long taps in {FOR_EVER} s"
                break
            emulator.wait(0.2)
            before = moves()
            least, most = tap(0.012 if short < 5 else ALWAYS_SEEN)
            emulator.wait(1.5)  # the panel needs less
            seen = moves() - before
            if most < NEVER_SEEN:
                short += 1
                wrong = f"a tap of at most {most * 1000:.0f} ms moved it" if seen else None
            elif least >= ALWAYS_SEEN:
                long += 1
                wrong = None if seen == 1 else f"a tap of at least {least * 1000:.0f} ms moved it {seen} times"
    except OSError as problem:
        wrong = str(problem)
    finally:
        emulator.end()
    return name, wrong, emulator.text(), time.monotonic() - began


def wrong_choice(content, chosen, recorded, state=None):
    """Reads the record and otadata by itself, with none of the code that wrote them."""
    at = flash.offsets()
    best = None
    for r in flash.records(content):
        best = max(best or (0, 0), (struct.unpack("<I", r[8:12])[0], r[12]))
    entries = []
    for i in range(2):
        e = content[at["otadata"][0] + i * 0x1000:][:32]
        if e[:4] != b"\xff" * 4 and struct.unpack("<I", e[28:])[0] == zlib.crc32(e[:4], 0xFFFFFFFF):
            entries.append((struct.unpack("<I", e[:4])[0], struct.unpack("<I", e[24:28])[0]))
    # One that was undone does not count.
    counts = [e for e in entries if e[1] not in (flash.ABORTED, flash.INVALID)]
    named = (max(counts)[0] - 1) % 2 if counts else None
    if named != chosen:
        return f"otadata names {named}, and not {chosen}"
    if state is not None and max(counts)[1] != state:
        return f"the entry's state is {max(counts)[1]:#x}, and not {state:#x}"
    if recorded and best is None:
        return "no valid record"
    if recorded and best[1] != chosen:
        return f"the record names {best[1]}, and not {chosen}"
    return None


def main():
    args = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    args.add_argument("--qemu", required=True)
    args.add_argument("--limit", type=float, default=LIMIT, help="seconds on the reader's clock for each thing it waits for")
    args.add_argument("--only", default="", help="cases with this text in their name")
    args.add_argument("--save", action="store_true", help="keep the pictures as the right ones")
    args.add_argument("--logs", type=pathlib.Path, help="a folder to keep the logs in")
    args = flash.parsed(args)
    flash.need("loader", "table", "one", "two", "menu", "menu whose panel hangs", *["menu for x4c"] * (flash.MACHINE == "x4pro"))
    names, bad = [n for n in [*cases(), SHORTEST] if args.only in n], 0
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
        folder = pathlib.Path(folder)
        for job in [pool.submit(shortest_press, args.qemu, folder, args.limit) if n == SHORTEST else
                    pool.submit(run_case, args.qemu, folder, n, args.limit, args.save) for n in names]:
            name, wrong, log, seconds = job.result()
            print(f"{'FAIL' if wrong else 'ok  '} {name} ({seconds:.0f} s){': ' + wrong if wrong else ''}")
            if args.logs or wrong:
                kept = keep_log(args.logs or FAILED, f"keys {name}", log)
            if wrong:
                bad += 1
                print(f"    its log: {kept}")
                print(*["    " + line for line in said(log)[-14:]], sep="\n")
    print(f"keys: {len(names) - bad} of {len(names)} cases as expected{ends()}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()
