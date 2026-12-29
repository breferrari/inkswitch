#pragma once

#include <stdint.h>

#include "isw_menu.h"
#include "slots.h"

// Draws the menu and returns its frame for the panel. `last` is the slot used last, or -1. `missing` is the name of the
// firmware that the third row puts back, if the menu has one. `message` may be empty, or have some lines.
const uint8_t *screen_draw(const isw_menu_t *menu, const slot_text_t slot[2], int last, const char *missing,
                           const char *message);

// A page without a choice: a title, some lines, and what the keys do.
const uint8_t *screen_page(const char *title, const char *lines, const char *keys);
