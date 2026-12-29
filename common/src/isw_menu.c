#include "isw_menu.h"

void isw_menu_begin(isw_menu_t *menu, const bool usable[2], int last, bool may_count)
{
    bool known = last == 0 || last == 1;
    menu->usable[0] = usable[0];
    menu->usable[1] = usable[1];
    menu->third = false;
    menu->at = known ? last : 0;
    menu->by_itself = known && usable[last] && may_count ? last : -1;
    menu->counting = menu->by_itself >= 0;
    if (!menu->counting && usable[1 - menu->at] && (known || !usable[menu->at])) menu->at = 1 - menu->at;
    menu->idle_ms = 0;
}

static bool can_be_marked(const isw_menu_t *menu, int row)
{
    return row == ISW_MENU_THIRD ? menu->third : menu->usable[row];
}

isw_do_t isw_menu_step(isw_menu_t *menu, isw_key_t key, uint32_t passed_ms)
{
    if (key == ISW_KEY_NONE) {
        uint32_t limit = menu->counting ? ISW_MENU_START_MS : ISW_MENU_LEFT_MS;
        menu->idle_ms = passed_ms > limit - menu->idle_ms ? limit : menu->idle_ms + passed_ms;
        if (menu->idle_ms < limit) return ISW_DO_NOTHING;
        if (menu->by_itself < 0) return ISW_DO_SLEEP;
        menu->at = menu->by_itself;
        return ISW_DO_START;
    }
    menu->idle_ms = 0;
    if (key == ISW_KEY_SELECT) {
        if (!can_be_marked(menu, menu->at)) return ISW_DO_NOTHING;
        return menu->at == ISW_MENU_THIRD ? ISW_DO_PUT_BACK : ISW_DO_START;
    }

    // Around the end, past what cannot be marked. With two rows, both directions lead to the other one.
    int step = key == ISW_KEY_NEXT ? 1 : 2, to = (menu->at + step) % 3;
    if (!can_be_marked(menu, to)) to = (to + step) % 3;
    bool moves = to != menu->at && can_be_marked(menu, to), counted = menu->counting;
    if (moves) menu->at = to;
    menu->counting = false;
    return moves || counted ? ISW_DO_DRAW : ISW_DO_NOTHING;
}

isw_do_t isw_menu_tap(isw_menu_t *menu, int slot)
{
    if (slot < 0 || !menu->usable[slot]) return ISW_DO_NOTHING;
    menu->at = slot;
    return ISW_DO_START;
}
