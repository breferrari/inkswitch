#include "check.h"
#include "isw_crash.h"

#define NOTE(why) (0x80000000u | (uint32_t)(why) << 16 | (uint32_t)(why))
#define COUNT(word) ((word) >> 21 & 3)

int main(void)
{
    CHECK("a panic", isw_crash_was_one(12, NOTE(4)));
    CHECK("the interrupt watchdog, by its note", isw_crash_was_one(12, NOTE(5)));
    CHECK("the task watchdog, by its note", isw_crash_was_one(3, NOTE(6)));
    CHECK("a drop of the voltage is none", !isw_crash_was_one(12, NOTE(9)));
    CHECK("a restart that was wanted", !isw_crash_was_one(12, 0));
    CHECK("a note without its top bit", !isw_crash_was_one(12, NOTE(4) & 0x7FFFFFFF));
    CHECK("a note whose halves differ", !isw_crash_was_one(12, 0x80050004));
    CHECK("a wake, whatever the word holds", !isw_crash_was_one(5, NOTE(4)));
    CHECK("a power-on", !isw_crash_was_one(1, NOTE(4)));
    CHECK("a reset over USB", !isw_crash_was_one(21, NOTE(4)));
    const int watchdogs[] = {7, 8, 9, 11, 13, 16, 17, 18};
    for (int i = 0; i < 8; i++) CHECK("a watchdog needs no note", isw_crash_was_one(watchdogs[i], 0));

    uint32_t w = isw_crash_count(0, false, false, 0, 100);
    CHECK_EQUAL("a first start", COUNT(w), 0);
    w = isw_crash_count(w, true, false, 0, 102);
    w = isw_crash_count(w, true, false, 0, 104);
    CHECK("two crashes are not too many", !isw_crash_too_many(w));
    uint32_t two = w;
    w = isw_crash_count(w, true, false, 0, 106);
    CHECK("three are", isw_crash_too_many(w));
    CHECK_EQUAL("and then it begins anew", COUNT(isw_crash_count(w, true, false, 0, 108)), 0);

    uint32_t cleared = 0; // reason 16 resets the register too: a firmware that hung early, or the end of a command of the installer
    for (uint32_t i = 0; i < 3; i++) cleared = isw_crash_count(0, isw_crash_was_one(16, 0), false, 0, 100 + i);
    CHECK_EQUAL("a watchdog that clears the register never counts up", COUNT(cleared), 0);

    CHECK_EQUAL("the menu slept: it stays so, however long after", isw_crash_count(w, false, true, 0, 1000000), w);
    CHECK_EQUAL("a choice in the menu begins anew", COUNT(isw_crash_count(w, false, false, 0, 108)), 0);
    CHECK_EQUAL("a firmware slept: it begins anew", COUNT(isw_crash_count(two, false, true, 0, 106)), 0);

    CHECK_EQUAL("a restart that was wanted ends the count", COUNT(isw_crash_count(two, false, false, 0, 106)), 0);
    CHECK_EQUAL("so does the other slot", COUNT(isw_crash_count(two, true, false, 1, 106)), 0);
    CHECK_EQUAL("a crash after 59 seconds counts", COUNT(isw_crash_count(two, true, false, 0, 104 + 59)), 3);
    CHECK_EQUAL("one after 60 does not", COUNT(isw_crash_count(two, true, false, 0, 104 + 60)), 0);
    CHECK_EQUAL("a firmware's own word stays", isw_crash_count(0x12345678, false, false, 0, 1), 0x12345678);
    uint32_t foreign = 0xFFFFFFFF;
    for (uint32_t i = 1; i <= 4; i++) foreign = isw_crash_count(foreign, true, false, 0, i);
    CHECK("also over crashes, which do not count then", foreign == 0xFFFFFFFF && !isw_crash_too_many(foreign));
    CHECK("the 0 of a power-on is written", isw_crash_count(0, false, false, 0, 1) != 0);
    CHECK("and it says nothing", !isw_crash_too_many(0xFFFFFFFF) && !isw_crash_too_many(0));

    w = isw_crash_count(0, false, false, 1, 0x1FFFFE); // the time in the word begins again
    CHECK_EQUAL("over the end of the clock", COUNT(isw_crash_count(w, true, false, 1, 0x200003)), 1);

    uint32_t start = isw_crash_count(0, false, false, 1, 5), checked = isw_checked_yes(start);
    CHECK("a new word does not say that the image was checked", !isw_checked(start, 1));
    CHECK("then it does, of its slot alone", isw_checked(checked, 1) && !isw_checked(checked, 0));
    CHECK("the next start has to say it again", !isw_checked(isw_crash_count(checked, false, false, 1, 6), 1));
    CHECK("it can be taken back", isw_checked_no(checked) == start);
    CHECK("it is no crash, and changes no count", isw_checked_yes(two) != two && COUNT(isw_checked_yes(two)) == COUNT(two));
    CHECK_EQUAL("a crash counts on beside it", COUNT(isw_crash_count(isw_checked_yes(two), true, false, 0, 106)), 3);
    w = isw_crash_count(isw_checked_yes(two), true, false, 0, 106);
    CHECK("the third crash takes it back, and so it is not there when the menu sleeps", isw_crash_too_many(w) && !isw_checked(isw_crash_count(w, false, true, 0, 900), 0));
    CHECK("a word of a firmware is left alone", isw_checked_yes(0x12345678) == 0x12345678 && isw_checked_no(0xFFFFFFFF) == 0xFFFFFFFF);
    CHECK("and never says it", !isw_checked(0xFFFFFFFF, 1) && !isw_checked(0, 0));
    bool time_says_it = false;
    for (uint32_t now = 1; now; now <<= 1) time_says_it |= isw_checked(isw_crash_count(0, false, false, 0, now), 0);
    CHECK("no time looks like it", !time_says_it);
    return finish("crash");
}
