#pragma once

#include "isw_menu.h"

typedef struct {
    char name[33];
    char version[33]; // empty if it is not known
} screen_slot_t;

// Draws the menu and shows it. `last` is the slot used last, or -1. `message` may be NULL.
void screen_show(const isw_menu_t *menu, const screen_slot_t slot[2], int last, const char *message);
