#include "check.h"
#include "isw_menu.h"

static isw_menu_t begin(bool first, bool second, int last, bool may_count)
{
    isw_menu_t menu;
    isw_menu_begin(&menu, (const bool[2]){first, second}, last, may_count);
    return menu;
}

int main(void)
{
    isw_menu_t m = begin(true, true, 1, true);
    CHECK_EQUAL("the slot used last is marked", m.at, 1);
    CHECK_EQUAL("nothing happens before the wait is over", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_START_MS - 1), ISW_DO_NOTHING);
    CHECK_EQUAL("then the slot used last starts", isw_menu_step(&m, ISW_KEY_NONE, 1), ISW_DO_START);
    CHECK_EQUAL("and it is still marked", m.at, 1);

    m = begin(true, true, 1, true);
    CHECK_EQUAL("next moves", isw_menu_step(&m, ISW_KEY_NEXT, 0), ISW_DO_DRAW);
    CHECK_EQUAL("to the other slot", m.at, 0);
    CHECK_EQUAL("a key ends the countdown", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_START_MS), ISW_DO_NOTHING);
    CHECK_EQUAL("previous moves too", isw_menu_step(&m, ISW_KEY_PREVIOUS, 0), ISW_DO_DRAW);
    CHECK_EQUAL("back again", m.at, 1);
    isw_menu_step(&m, ISW_KEY_NEXT, 0);
    CHECK_EQUAL("a key starts the wait anew", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_LEFT_MS - 1), ISW_DO_NOTHING);
    CHECK_EQUAL("then something starts", isw_menu_step(&m, ISW_KEY_NONE, 5), ISW_DO_START);
    CHECK_EQUAL("the slot used last, not the marked one", m.at, 1);

    m = begin(true, true, 1, true);
    isw_menu_step(&m, ISW_KEY_NEXT, 0);
    CHECK_EQUAL("select starts", isw_menu_step(&m, ISW_KEY_SELECT, 0), ISW_DO_START);
    CHECK_EQUAL("the marked one", m.at, 0);

    m = begin(true, false, 0, true);
    CHECK_EQUAL("a key with one firmware ends the countdown", isw_menu_step(&m, ISW_KEY_NEXT, 0), ISW_DO_DRAW);
    CHECK_EQUAL("and moves nowhere", m.at, 0);
    CHECK_EQUAL("a second one changes nothing", isw_menu_step(&m, ISW_KEY_NEXT, 0), ISW_DO_NOTHING);

    m = begin(true, true, 1, false);
    CHECK_EQUAL("a slot that failed does not start by itself", m.counting, false);
    CHECK_EQUAL("and the other one is marked", m.at, 0);
    CHECK_EQUAL("and nothing starts without a choice", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_LEFT_MS), ISW_DO_SLEEP);
    m = begin(true, false, 1, true);
    CHECK_EQUAL("a slot that is empty now does not start by itself", m.counting, false);
    CHECK_EQUAL("and the one that is there is marked", m.at, 0);
    m = begin(false, true, -1, true);
    CHECK_EQUAL("nothing used last: no countdown", m.counting, false);
    CHECK_EQUAL("the first that is there is marked", m.at, 1);
    m = begin(true, true, -1, true);
    CHECK_EQUAL("nothing used last, two there", m.at, 0);
    m = begin(false, false, -1, true);
    CHECK_EQUAL("nothing there: select does nothing", isw_menu_step(&m, ISW_KEY_SELECT, 0), ISW_DO_NOTHING);
    CHECK_EQUAL("nothing there: it sleeps", isw_menu_step(&m, ISW_KEY_NONE, UINT32_MAX), ISW_DO_SLEEP);

    m = begin(true, true, 1, true);
    m.third = true;
    CHECK_EQUAL("a third row is not marked at first", m.at, 1);
    CHECK_EQUAL("next leads to it", isw_menu_step(&m, ISW_KEY_NEXT, 0) == ISW_DO_DRAW && m.at == ISW_MENU_THIRD, true);
    CHECK_EQUAL("select there starts nothing", isw_menu_step(&m, ISW_KEY_SELECT, 0), ISW_DO_PUT_BACK);
    CHECK_EQUAL("left alone there, a firmware starts", isw_menu_step(&m, ISW_KEY_NONE, ISW_MENU_LEFT_MS), ISW_DO_START);
    CHECK_EQUAL("the slot used last", m.at, 1);
    m = begin(true, true, 1, true);
    m.third = true;
    int seen[4];
    for (int i = 0; i < 4; i++) isw_menu_step(&m, ISW_KEY_NEXT, 0), seen[i] = m.at;
    CHECK("next goes around", seen[0] == 2 && seen[1] == 0 && seen[2] == 1 && seen[3] == 2);
    for (int i = 0; i < 4; i++) isw_menu_step(&m, ISW_KEY_PREVIOUS, 0), seen[i] = m.at;
    CHECK("previous goes the other way", seen[0] == 1 && seen[1] == 0 && seen[2] == 2 && seen[3] == 1);
    m = begin(false, true, 1, true);
    m.third = true;
    isw_menu_step(&m, ISW_KEY_PREVIOUS, 0);
    CHECK_EQUAL("past an empty slot", m.at, ISW_MENU_THIRD);
    isw_menu_step(&m, ISW_KEY_NEXT, 0);
    CHECK_EQUAL("and back past it", m.at, 1);
    return finish("menu");
}
