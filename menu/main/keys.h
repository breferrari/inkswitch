#pragma once

#include <stdbool.h>

#include "isw_menu.h"

// The three buttons.

void keys_open(void);

// The key that is held for two looks, or none. Takes one look's time.
isw_key_t keys_next(void);

// So that one press counts once, and that the firmware that starts next does not take it for its own.
// False if a key stays down.
bool keys_wait_for_release(void);

// Lets Power end the deep sleep that follows.
void keys_wake_by_power(void);
