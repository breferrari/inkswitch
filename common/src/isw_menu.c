#include "isw_menu.h"

void isw_menu_begin(isw_menu_t *menu, const bool usable[2], int last, bool may_count)
{
    bool known = last == 0 || last == 1;
    menu->usable[0] = usable[0];
    menu->usable[1] = usable[1];
    menu->at = known ? last : 0;
    menu->by_itself = known && usable[last] && may_count ? last : -1;
    menu->counting = menu->by_itself >= 0;
    if (!menu->counting && usable[1 - menu->at] && (known || !usable[menu->at])) menu->at = 1 - menu->at;
    menu->idle_ms = 0;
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
    if (key == ISW_KEY_SELECT) return menu->usable[menu->at] ? ISW_DO_START : ISW_DO_NOTHING;

    // With two slots, both directions lead to the other one.
    bool moves = menu->usable[1 - menu->at], counted = menu->counting;
    if (moves) menu->at = 1 - menu->at;
    menu->counting = false;
    return moves || counted ? ISW_DO_DRAW : ISW_DO_NOTHING;
}

isw_do_t isw_menu_tap(isw_menu_t *menu, int slot)
{
    if (slot < 0 || !menu->usable[slot]) return ISW_DO_NOTHING;
    menu->at = slot;
    return ISW_DO_START;
}
