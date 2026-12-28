#include <stdio.h>

#include "isw_menu.h"

static int failed, count;

static void check(const char *name, int got, int want)
{
    count++;
    if (got != want) {
        failed++;
        printf("FAIL %s: got %d, want %d\n", name, got, want);
    }
}

static isw_menu_t begin(bool first, bool second, int last, bool may_count)
{
    isw_menu_t menu;
    isw_menu_begin(&menu, (const bool[2]){first, second}, last, may_count);
    return menu;
}

int main(void)
{
    isw_menu_t m = begin(true, true, 1, true);
    check("the slot used last is marked", m.at, 1);
    check("nothing happens before the wait is over", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_START_MS - 1), ISW_DO_NOTHING);
    check("then the slot used last starts", isw_menu_step(&m, ISW_KEY_NONE, 1), ISW_DO_START);
    check("and it is still marked", m.at, 1);

    m = begin(true, true, 1, true);
    check("next moves", isw_menu_step(&m, ISW_KEY_NEXT, 0), ISW_DO_DRAW);
    check("to the other slot", m.at, 0);
    check("a key ends the countdown", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_START_MS), ISW_DO_NOTHING);
    check("previous moves too", isw_menu_step(&m, ISW_KEY_PREVIOUS, 0), ISW_DO_DRAW);
    check("back again", m.at, 1);
    isw_menu_step(&m, ISW_KEY_NEXT, 0);
    check("a key starts the wait anew", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_LEFT_MS - 1), ISW_DO_NOTHING);
    check("then something starts", isw_menu_step(&m, ISW_KEY_NONE, 5), ISW_DO_START);
    check("the slot used last, not the marked one", m.at, 1);

    m = begin(true, true, 1, true);
    isw_menu_step(&m, ISW_KEY_NEXT, 0);
    check("select starts", isw_menu_step(&m, ISW_KEY_SELECT, 0), ISW_DO_START);
    check("the marked one", m.at, 0);

    m = begin(true, false, 0, true);
    check("a key with one firmware ends the countdown", isw_menu_step(&m, ISW_KEY_NEXT, 0), ISW_DO_DRAW);
    check("and moves nowhere", m.at, 0);
    check("a second one changes nothing", isw_menu_step(&m, ISW_KEY_NEXT, 0), ISW_DO_NOTHING);

    m = begin(true, true, 1, false);
    check("a slot that failed does not start by itself", m.counting, false);
    check("and the other one is marked", m.at, 0);
    check("and nothing starts without a choice", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_LEFT_MS), ISW_DO_SLEEP);
    m = begin(true, false, 1, true);
    check("a slot that is empty now does not start by itself", m.counting, false);
    check("and the one that is there is marked", m.at, 0);
    m = begin(false, true, -1, true);
    check("nothing used last: no countdown", m.counting, false);
    check("the first that is there is marked", m.at, 1);
    m = begin(true, true, -1, true);
    check("nothing used last, two there", m.at, 0);
    m = begin(false, false, -1, true);
    check("nothing there: select does nothing", isw_menu_step(&m, ISW_KEY_SELECT, 0), ISW_DO_NOTHING);
    check("nothing there: it sleeps", isw_menu_step(&m, ISW_KEY_NONE, UINT32_MAX), ISW_DO_SLEEP);

    if (failed) return 1;
    printf("menu: %d checks passed\n", count);
    return 0;
}
