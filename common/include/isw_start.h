#pragma once

// What the loader tries at a start, in order. For a reader that has a menu app and two slots.

typedef enum {
    ISW_BY_HAND, // a power-on or a reset from outside: the owner gets the boot menu
    ISW_GIVE_UP, // the chosen slot crashed too often: the owner gets the boot menu too
    ISW_GO_ON,   // a wake from sleep, or a restart that the running software asked for or caused
} isw_start_t;

typedef enum {
    ISW_TRY_SLOT_0 = 0,
    ISW_TRY_SLOT_1 = 1,
    ISW_TRY_MENU,
} isw_try_t;

#define ISW_TRIES 3

// `named` is the slot that otadata names, or anything else if it names none. The slot that nobody chose always comes
// last: it starts only if neither the choice nor the menu does, because a reader that starts something is better than
// one that starts nothing.
void isw_start_order(isw_start_t start, int named, isw_try_t order[ISW_TRIES]);
