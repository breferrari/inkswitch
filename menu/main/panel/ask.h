#pragma once

#include "freeink.h"

// False if the panel has none of the controllers that freeink.h names. `variant` is the id that it gave.
bool ask_panel(freeink_panel_t *panel, uint8_t *variant);
