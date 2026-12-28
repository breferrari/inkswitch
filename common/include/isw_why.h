#pragma once

#include <stdbool.h>

// Why the boot menu says something to the owner. It decides nothing about what starts: isw_menu.h does.

typedef enum {
    ISW_WHY_NOTHING,        // an opening like any other
    ISW_WHY_EMPTY,          // no slot has an image that can start
    ISW_WHY_NONE_CHOSEN,    // there is one, and the slot used last is not known or cannot start
    ISW_WHY_CRASHES,        // the slot used last crashed too often
    ISW_WHY_NO_START,       // it did not start
    ISW_WHY_UPDATE,         // an update did not confirm itself. Nothing is known of another slot that starts
    ISW_WHY_UPDATE_INSTEAD, // the same, and the slot used last starts in its place
    ISW_WHY_UNDONE,         // an update was undone while the menu was not open, and the slot used last starts
    ISW_WHY_WENT_BACK,      // a firmware went back to the one before, by its own call
    ISW_WHY_DISPLACED,      // an update was written over a firmware
} isw_why_t;

typedef struct {
    bool usable[2];  // an image is there
    int last;        // the slot that starts without a choice, or -1
    int unconfirmed; // the slot of an update that was started once and did not confirm itself, or -1
    bool by_hand;    // the owner opened the menu. If not, `last` has just failed
    bool crashes;    // the loader counted too many
    bool undone;    // the owner has not heard of it yet
    bool went_back; // if undone: the firmware did it, and not the loader
    bool displaced;
} isw_seen_t;

isw_why_t isw_menu_why(const isw_seen_t *seen);
