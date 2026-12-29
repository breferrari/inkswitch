#include "check.h"
#include "isw_menu.h"
#include "isw_rows.h"
#include "isw_tap.h"

// A finger that comes down, does this, and is lifted.
static bool tapped(uint32_t ms, int by_x, int by_y)
{
    isw_tap_t tap;
    isw_tap_begin(&tap, false);
    bool early = isw_tap_step(&tap, ISW_FINGER_DOWN, 200, 200, 20) || isw_tap_step(&tap, ISW_FINGER_SAME, 0, 0, ms);
    if (by_x || by_y) early |= isw_tap_step(&tap, ISW_FINGER_DOWN, 200 + by_x, 200 + by_y, 0);
    return isw_tap_step(&tap, ISW_FINGER_UP, 0, 0, 0) && !early && tap.x == 200 && tap.y == 200;
}

int main(void)
{
    CHECK_EQUAL("a short touch is a tap", tapped(100, 0, 0), true);
    CHECK_EQUAL("just short enough", tapped(ISW_TAP_MS - 1, 0, 0), true);
    CHECK_EQUAL("a finger that lies there is none", tapped(ISW_TAP_MS, 0, 0), false);
    CHECK_EQUAL("for however long", tapped(UINT32_MAX, 0, 0), false);
    CHECK_EQUAL("a finger is never quite still", tapped(100, ISW_TAP_MOVE, -ISW_TAP_MOVE), true);
    CHECK_EQUAL("a slide is none", tapped(100, ISW_TAP_MOVE + 1, 0), false);
    CHECK_EQUAL("in no direction", tapped(100, 0, -ISW_TAP_MOVE - 1), false);

    isw_tap_t tap;
    isw_tap_begin(&tap, false);
    isw_tap_step(&tap, ISW_FINGER_DOWN, 200, 200, 0);
    isw_tap_step(&tap, ISW_FINGER_DOWN, 300, 200, 20);
    isw_tap_step(&tap, ISW_FINGER_DOWN, 200, 200, 20);
    CHECK_EQUAL("a slide that comes back is none", isw_tap_step(&tap, ISW_FINGER_UP, 0, 0, 20), false);
    isw_tap_step(&tap, ISW_FINGER_DOWN, 10, 20, 5000);
    CHECK_EQUAL("the next one is a tap again", isw_tap_step(&tap, ISW_FINGER_UP, 0, 0, 20), true);
    CHECK_EQUAL("one tap counts once", isw_tap_step(&tap, ISW_FINGER_UP, 0, 0, 20), false);

    isw_tap_begin(&tap, true);
    isw_tap_step(&tap, ISW_FINGER_DOWN, 200, 200, 20);
    CHECK_EQUAL("a finger from before counts for nothing", isw_tap_step(&tap, ISW_FINGER_UP, 0, 0, 20), false);
    isw_tap_begin(&tap, false);
    CHECK_EQUAL("nor does one that was only seen to go", isw_tap_step(&tap, ISW_FINGER_UP, 0, 0, 20), false);

    int right = ISW_ROWS_LEFT + ISW_ROWS_WIDTH - 1, second = ISW_ROWS_TOP + ISW_ROWS_STEP;
    CHECK_EQUAL("the first corner of a row", isw_row_at(ISW_ROWS_LEFT, ISW_ROWS_TOP), 0);
    CHECK_EQUAL("and its last", isw_row_at(right, ISW_ROWS_TOP + ISW_ROWS_HEIGHT - 1), 0);
    CHECK_EQUAL("the second row", isw_row_at(right, second), 1);
    CHECK_EQUAL("between the two", isw_row_at(200, second - 1), -1);
    CHECK_EQUAL("above", isw_row_at(200, ISW_ROWS_TOP - 1), -1);
    CHECK_EQUAL("below", isw_row_at(200, second + ISW_ROWS_HEIGHT), -1);
    CHECK_EQUAL("beside, left", isw_row_at(ISW_ROWS_LEFT - 1, second), -1);
    CHECK_EQUAL("beside, right", isw_row_at(right + 1, second), -1);

    isw_menu_t menu;
    isw_menu_begin(&menu, (const bool[2]){true, false}, 0, true);
    CHECK_EQUAL("a tap on an empty slot does nothing", isw_menu_tap(&menu, 1), ISW_DO_NOTHING);
    CHECK_EQUAL("nor one beside the rows", isw_menu_tap(&menu, -1), ISW_DO_NOTHING);
    CHECK_EQUAL("the count goes on", menu.counting && menu.at == 0, true);
    isw_menu_begin(&menu, (const bool[2]){true, true}, 0, true);
    CHECK_EQUAL("a tap on a firmware starts", isw_menu_tap(&menu, 1), ISW_DO_START);
    CHECK_EQUAL("that one", menu.at, 1);
    return finish("tap");
}
