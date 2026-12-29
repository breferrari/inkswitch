#!/usr/bin/env python3
"""Tests the stopwatch of emulator.py with two made clocks. It needs no emulator."""
import types
import unittest

import emulator
from emulator import FOR_EVER, STILL, TICKS, Emulator, Stopwatch


class Clocks:
    """The reader's clock, in ticks, and the computer's, in seconds."""

    def __init__(self):
        self.reader, self.computer = 1000, 50.0

    def go(self, reader, computer):
        self.reader += int(reader * TICKS)
        self.computer += computer

    def watch(self, limit=10):
        return Stopwatch(lambda: self.reader, limit, lambda: self.computer)


class Time(unittest.TestCase):
    def setUp(self):
        self.clocks = Clocks()
        self.watch = self.clocks.watch()

    def test_a_busy_computer_costs_the_reader_nothing(self):
        for _ in range(9):
            self.clocks.go(1, STILL - 1)
            self.assertEqual(self.watch.over(), (None, False))

    def test_the_readers_time_is_over(self):
        self.clocks.go(9, 0.1)
        self.assertEqual(self.watch.over(), (None, False))
        self.clocks.go(2, 0.1)
        self.assertEqual(self.watch.over(), ("the reader's time was over", True))
        self.assertEqual(str(self.watch), "11.0 s passed on the reader's clock, and 0.2 s on the computer's")

    def test_a_clock_that_stands_still(self):
        self.clocks.go(1, 1)
        self.watch.over()
        self.clocks.go(0, STILL)
        self.assertEqual(self.watch.over(), (None, False))
        self.clocks.go(0, 1)
        self.assertEqual(self.watch.over(), ("the reader's clock stood still", False))

    def test_a_clock_that_creeps(self):
        for _ in range(FOR_EVER // 10):
            self.clocks.go(0.001, 10)
            self.assertEqual(self.watch.over(), (None, False))
        self.clocks.go(0.001, 10)
        self.assertEqual(self.watch.over()[1], False)
        self.assertIsNotNone(self.watch.over()[0])

    def test_a_reader_that_restarts_in_a_loop(self):
        for _ in range(3):  # each start lasts for three seconds, and the script looks at each of them
            for _ in range(3):
                self.clocks.go(1, 1)
                self.assertEqual(self.watch.over(), (None, False))
            self.clocks.reader = 0
        self.clocks.go(1, 1)
        self.assertEqual(self.watch.over(), (None, False))
        self.clocks.go(1, 1)
        self.assertEqual(self.watch.over(), ("the reader's time was over", True))


class Waits(unittest.TestCase):
    """`until`, on a reader that is no more than its clock."""

    def setUp(self):
        self.reader = types.SimpleNamespace(ticks=lambda: self.now, short=[], process=types.SimpleNamespace(poll=lambda: None))
        self.now = 0
        self.addCleanup(emulator.ENDS.clear)

    def until(self, true, step):
        def rest():
            self.now += int(step * TICKS)
        return Emulator.until(self.reader, true, 10, rest)

    def test_what_comes_in_time(self):
        self.assertTrue(self.until(lambda: self.now >= 5 * TICKS, 1))
        self.assertEqual((self.reader.short, emulator.ends()), ([], ""))

    def test_what_never_comes(self):
        self.assertFalse(self.until(lambda: False, 1))
        self.assertIn("the reader's time was over", self.reader.short[0])
        self.assertEqual(emulator.ends(), ". Waits that failed: 1 by the reader's clock, 0 because it stood still")

    def test_a_script_that_was_away_while_it_came(self):
        # The computer gave the script no time between two looks, and the reader ran far ahead.
        looks = iter([False, False, True, True])
        self.assertTrue(self.until(lambda: next(looks), 1000))
        self.assertEqual(emulator.ENDS, [])

    def test_a_reader_that_ends(self):
        self.reader.process.poll = lambda: 1
        self.assertFalse(self.until(lambda: False, 1))
        self.assertEqual(emulator.ENDS, [])

    def test_a_clock_that_cannot_be_read(self):
        def gone():
            raise OSError("no answer")
        self.reader.ticks = gone
        self.assertFalse(self.until(lambda: False, 1))
        self.assertIn("no answer", self.reader.short[0])
        self.assertEqual(emulator.ENDS, [False])


if __name__ == "__main__":
    unittest.main()
