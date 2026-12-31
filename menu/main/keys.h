#pragma once

#include "isw_menu.h"

// The keys of the reader, by what each does in the menu. ISW_KEYS in its profile says which.

void keys_open(void);

// The key that is held for two looks, or none. Takes one look's time.
isw_key_t keys_next(void);

// So that one press counts once, and that the firmware that starts next does not take it for its own.
// A key that stays down is given up after a while, and counts for nothing until it was up once.
void keys_wait_for_release(void);

// Lets Power end the deep sleep that follows.
void keys_wake_by_power(void);
