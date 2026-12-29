#pragma once

#include <stdbool.h>
#include <stdint.h>

// What the boot menu does with a key and with time. It draws nothing and starts nothing: the caller does.

#define ISW_MENU_START_MS (30 * 1000)     // then the slot used last starts
#define ISW_MENU_LEFT_MS (5 * 60 * 1000)  // the same after a key, for an owner who walked away

#define ISW_MENU_THIRD 2

typedef enum { ISW_KEY_NONE, ISW_KEY_PREVIOUS, ISW_KEY_NEXT, ISW_KEY_SELECT } isw_key_t;

typedef enum {
    ISW_DO_NOTHING,
    ISW_DO_DRAW,
    ISW_DO_START, // the slot `at`
    ISW_DO_SLEEP, // nothing can start by itself
    ISW_DO_PUT_BACK, // the third row
} isw_do_t;

typedef struct {
    bool usable[2];   // an image is there
    bool third;       // there is a row below the slots, to put a firmware back. It never starts by itself
    int at;           // the row that is marked: a slot, or ISW_MENU_THIRD
    int by_itself;    // the slot that starts without a choice, or -1
    bool counting;    // no key was pressed yet, and by_itself is a slot
    uint32_t idle_ms; // since the last key
} isw_menu_t;

// There is no third row until the caller sets it. `last` is the slot used last, or -1. `may_count` is false if that slot has just failed to start.
void isw_menu_begin(isw_menu_t *menu, const bool usable[2], int last, bool may_count);

// `passed_ms` is the time since the call before.
isw_do_t isw_menu_step(isw_menu_t *menu, isw_key_t key, uint32_t passed_ms);

// A tap on the row of this slot starts it. With -1, or on an empty slot, it does nothing.
isw_do_t isw_menu_tap(isw_menu_t *menu, int slot);
