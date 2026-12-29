#pragma once

#include <stdbool.h>
#include <stdint.h>

// Counts the crashes of a firmware that comes up and falls over at once. A hosted firmware cannot tell us that it started
// well, so crashes are counted and not starts. The count is one word that outlives a reset, and is never in the flash.

#define ISW_CRASH_SOON_S 60 // a crash later than this is no failed start
#define ISW_CRASH_LIMIT 3

// Whether the software that ran before ended in a crash. `reason` is the chip's reset reason. `note` is the word in which
// ESP-IDF's panic handler says why it restarts the chip; after a sleep the same word holds something else.
bool isw_crash_was_one(int reason, uint32_t note);

// The new word for a start of `slot`, 0 or 1, at `now` in seconds of a clock that a reset does not stop. `kept` is the word
// of the start before. 0 is an unused register. Any other word without our mark is a firmware's: it comes back as it is,
// and nothing is counted. `woke` is a wake from deep sleep. With too many crashes in `kept` it was the menu that slept, because a
// firmware's start would have begun a new count. So the word stays, and the menu comes again.
uint32_t isw_crash_count(uint32_t kept, bool crashed, bool woke, int slot, uint32_t now);

// The same word notes that the image in its slot was checked from end to end and started, so that a wake need not read all of
// it again. A new word does not say so. isw_checked_yes and isw_checked_no leave a word that is not ours as it is.
uint32_t isw_checked_yes(uint32_t word);
uint32_t isw_checked_no(uint32_t word);

// Whether the word says it of this slot.
bool isw_checked(uint32_t word, int slot);

// Whether the word says that the slot crashed too often. Then the menu app starts in its place.
bool isw_crash_too_many(uint32_t word);
