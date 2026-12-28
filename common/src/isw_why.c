#include "isw_why.h"

isw_why_t isw_menu_why(const isw_seen_t *seen)
{
    bool starts = (seen->last == 0 || seen->last == 1) && seen->usable[seen->last];
    if (!seen->usable[0] && !seen->usable[1]) return ISW_WHY_EMPTY;
    // Before an update that is not confirmed: that the firmware which should run now fails is the more urgent of the two.
    if (starts && !seen->by_hand) return seen->crashes ? ISW_WHY_CRASHES : ISW_WHY_NO_START;
    if (seen->unconfirmed >= 0) {
        return starts && seen->last != seen->unconfirmed ? ISW_WHY_UPDATE_INSTEAD : ISW_WHY_UPDATE;
    }
    if (!starts) return ISW_WHY_NONE_CHOSEN;
    // Before a firmware that was overwritten: that is said at each opening, and this once.
    if (seen->undone) return seen->went_back ? ISW_WHY_WENT_BACK : ISW_WHY_UNDONE;
    return seen->displaced ? ISW_WHY_DISPLACED : ISW_WHY_NOTHING;
}
