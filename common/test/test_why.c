#include "check.h"
#include "isw_why.h"

int main(void)
{
    const isw_seen_t usual = {.usable = {true, true}, .last = 0, .unconfirmed = -1, .by_hand = true};
    isw_seen_t s = usual;
    CHECK_EQUAL("an opening like any other", isw_menu_why(&s), ISW_WHY_NOTHING);
    s.displaced = true;
    CHECK_EQUAL("a firmware was overwritten", isw_menu_why(&s), ISW_WHY_DISPLACED);
    s.undone = true;
    CHECK_EQUAL("an update that was undone comes first", isw_menu_why(&s), ISW_WHY_UNDONE);
    s.went_back = true;
    CHECK_EQUAL("and so does a firmware that went back", isw_menu_why(&s), ISW_WHY_WENT_BACK);
    s.unconfirmed = 1;
    CHECK_EQUAL("an update on trial comes first", isw_menu_why(&s), ISW_WHY_UPDATE_INSTEAD);
    s.by_hand = false;
    CHECK_EQUAL("a slot that did not start comes before both", isw_menu_why(&s), ISW_WHY_NO_START);
    s.crashes = true;
    CHECK_EQUAL("and so does one that crashes", isw_menu_why(&s), ISW_WHY_CRASHES);

    s = usual;
    s.crashes = true;
    CHECK_EQUAL("a count of crashes says nothing after a reset by hand", isw_menu_why(&s), ISW_WHY_NOTHING);

    s = usual;
    s.unconfirmed = 1;
    s.last = -1;
    CHECK_EQUAL("the update was the only entry", isw_menu_why(&s), ISW_WHY_UPDATE);
    s.last = 1;
    CHECK_EQUAL("both entries name its slot: there is no other", isw_menu_why(&s), ISW_WHY_UPDATE);
    s.last = 0;
    s.usable[0] = false;
    CHECK_EQUAL("the other slot cannot start: it is not promised", isw_menu_why(&s), ISW_WHY_UPDATE);

    s = usual;
    s.last = -1;
    CHECK_EQUAL("otadata names none, and there are images", isw_menu_why(&s), ISW_WHY_NONE_CHOSEN);
    s.by_hand = false;
    CHECK_EQUAL("the same after a restart: nothing has failed", isw_menu_why(&s), ISW_WHY_NONE_CHOSEN);
    s.last = 1;
    s.usable[1] = false;
    CHECK_EQUAL("the slot used last is empty now", isw_menu_why(&s), ISW_WHY_NONE_CHOSEN);
    s.usable[0] = false;
    s.unconfirmed = 1;
    CHECK_EQUAL("no image at all", isw_menu_why(&s), ISW_WHY_EMPTY);
    return finish("why");
}
