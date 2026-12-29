#include "isw_tap.h"

#include <stdlib.h>

void isw_tap_begin(isw_tap_t *tap, bool there)
{
    *tap = (isw_tap_t){.down = there, .spoiled = there};
}

bool isw_tap_step(isw_tap_t *tap, isw_finger_t finger, int x, int y, uint32_t passed_ms)
{
    if (tap->down) {
        tap->ms = passed_ms > ISW_TAP_MS - tap->ms ? ISW_TAP_MS : tap->ms + passed_ms;
        if (tap->ms >= ISW_TAP_MS) tap->spoiled = true;
    }
    if (finger == ISW_FINGER_DOWN) {
        if (!tap->down) *tap = (isw_tap_t){.down = true, .x = x, .y = y};
        if (abs(x - tap->x) > ISW_TAP_MOVE || abs(y - tap->y) > ISW_TAP_MOVE) tap->spoiled = true;
    }
    if (finger != ISW_FINGER_UP || !tap->down) return false;
    tap->down = false;
    return !tap->spoiled;
}
