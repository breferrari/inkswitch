#pragma once

#include <stdint.h>

#include "isw_menu.h"
#include "slots.h"

// Draws the menu and returns its frame for the panel. `last` is the slot used last, or -1. `message` may be empty, or have two
// lines.
const uint8_t *screen_draw(const isw_menu_t *menu, const slot_text_t slot[2], int last, const char *message);
