#include "isw_crash.h"

// The word: a mark in bits 24 to 31, the slot in 23, the count in 21 and 22, and the time of the start below.
#define MARK 0xC5u
#define TIME_MASK 0x1FFFFFu

bool isw_crash_was_one(int reason, uint32_t note)
{
    switch (reason) {
    case 7: case 8: case 9: case 11: case 13: case 16: case 17: case 18: // the watchdogs
        return true;
    case 3: case 12: { // by software: only the note tells a crash from a restart that was wanted
        uint32_t why = note & 0x7FFF;
        // It has the top bit set and the reason twice. 4 is a panic, 5 and 6 are the watchdogs of ESP-IDF. A drop of the
        // voltage, 9, leaves a note too, and is not the firmware's fault.
        return note >> 31 && (note >> 16 & 0x7FFF) == why && why >= 4 && why <= 6;
    }
    default:
        return false;
    }
}

static uint32_t count_of(uint32_t word)
{
    return word >> 21 & 3;
}

uint32_t isw_crash_count(uint32_t kept, bool crashed, bool woke, int slot, uint32_t now)
{
    if (kept && kept >> 24 != MARK) return kept; // a firmware keeps something of its own there
    if (woke && isw_crash_too_many(kept)) return kept;

    bool same = kept && (int)(kept >> 23 & 1) == slot;
    bool soon = ((now - kept) & TIME_MASK) < ISW_CRASH_SOON_S;
    // After the limit the menu app ran, so that count is used up.
    uint32_t count = crashed && same && soon && !isw_crash_too_many(kept) ? count_of(kept) + 1 : 0;
    return MARK << 24 | (uint32_t)slot << 23 | count << 21 | (now & TIME_MASK);
}

bool isw_crash_too_many(uint32_t word)
{
    return word >> 24 == MARK && count_of(word) >= ISW_CRASH_LIMIT;
}
