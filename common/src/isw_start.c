#include "isw_start.h"

#include <stdbool.h>

void isw_start_order(isw_start_t start, int named, isw_try_t order[ISW_TRIES])
{
    bool chosen = named == ISW_TRY_SLOT_0 || named == ISW_TRY_SLOT_1;
    isw_try_t slot = chosen ? (isw_try_t)named : ISW_TRY_SLOT_0;
    bool menu_first = start == ISW_BY_HAND || !chosen;
    order[0] = menu_first ? ISW_TRY_MENU : slot;
    order[1] = menu_first ? slot : ISW_TRY_MENU;
    order[2] = slot == ISW_TRY_SLOT_0 ? ISW_TRY_SLOT_1 : ISW_TRY_SLOT_0;
}
