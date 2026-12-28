#include "check.h"
#include "isw_undone.h"

#define COUNTS(n) {ISW_ENTRY_COUNTS, n}
#define ABORTED(n) {ISW_ENTRY_ABORTED, n}
#define INVALID(n) {ISW_ENTRY_INVALID, n}
#define NONE {ISW_ENTRY_NONE, 0xFFFFFFFFu}

static int entry(isw_entry_t a, isw_entry_t b)
{
    return isw_undone_entry((isw_entry_t[2]){a, b});
}

int main(void)
{
    const isw_entry_t counts2 = COUNTS(2), counts3 = COUNTS(3), aborted3 = ABORTED(3), invalid3 = INVALID(3), none = NONE;
    CHECK_EQUAL("the loader undid it", entry(counts2, aborted3), 1);
    CHECK_EQUAL("the firmware went back", entry(counts2, invalid3), 1);
    CHECK_EQUAL("in the first sector", entry(aborted3, counts2), 0);
    CHECK_EQUAL("both count", entry(counts2, counts3), -1);
    CHECK_EQUAL("an older one", entry((isw_entry_t)COUNTS(4), aborted3), -1);
    CHECK_EQUAL("the same sequence", entry(counts3, aborted3), -1);
    CHECK_EQUAL("no other counts", entry(none, aborted3), -1);
    CHECK_EQUAL("both were undone", entry((isw_entry_t)INVALID(2), aborted3), -1);
    CHECK_EQUAL("empty", entry(none, none), -1);

    isw_record_t r = {.otadata_seen = {ISW_NOT_TOLD, ISW_NOT_TOLD}};
    const isw_entry_t undone[2] = {COUNTS(2), ABORTED(3)}, trial[2] = {COUNTS(2), COUNTS(3)};
#define SEEN(a, b) (r.otadata_seen[0] == (a) && r.otadata_seen[1] == (b))
    CHECK("no entry is no news", !isw_undone_is_news(&r, undone, -1));
    CHECK("it is news", isw_undone_is_news(&r, undone, 1));
    isw_undone_keep(&r, undone, -1);
    CHECK("a write of the record for another reason leaves it news", SEEN(ISW_NOT_TOLD, ISW_NOT_TOLD));
    isw_undone_keep(&r, undone, 1);
    CHECK("told, and the entry that counts is not kept", SEEN(ISW_NOT_TOLD, 3));
    CHECK("no news any more", !isw_undone_is_news(&r, undone, 1));
    isw_undone_keep(&r, undone, -1);
    CHECK("the next write keeps that", SEEN(ISW_NOT_TOLD, 3));

    CHECK("as long as it stays undone, nothing is over", !isw_undone_is_over(&r, undone));
    CHECK("on trial once more: over", isw_undone_is_over(&r, trial));
    isw_undone_keep(&r, trial, -1);
    CHECK("and then not again", !isw_undone_is_over(&r, trial));
    CHECK("on trial once more: it may be undone again", SEEN(ISW_NOT_TOLD, ISW_NOT_TOLD));
    CHECK("and that is news", isw_undone_is_news(&r, undone, 1));

    // While no entry counts, what was told stays told. The choice of the owner may bring a lower sequence beside it.
    const isw_entry_t alone[2] = {NONE, ABORTED(3)}, chosen[2] = {COUNTS(1), ABORTED(3)};
    isw_undone_keep(&r, undone, 1);
    CHECK("no entry counts: not over", !isw_undone_is_over(&r, alone));
    isw_undone_keep(&r, alone, -1);
    CHECK("and no news after a choice", SEEN(ISW_NOT_TOLD, 3) && !isw_undone_is_news(&r, chosen, 1));

    // An update with the same sequence, with no opening of the menu while it was on trial.
    isw_undone_keep(&r, undone, 1);
    isw_undone_forget(&r, 1);
    CHECK("another image in the other slot changes nothing", SEEN(ISW_NOT_TOLD, 3));
    isw_undone_forget(&r, 0);
    CHECK("another image in its slot: news again", isw_undone_is_news(&r, undone, 1));

    // A sequence that counted when a record was written by an older rule, and in a record that was just made.
    r = (isw_record_t){0};
    isw_undone_keep(&r, trial, -1);
    CHECK("a new record keeps nothing", SEEN(ISW_NOT_TOLD, ISW_NOT_TOLD));
    return finish("undone");
}
