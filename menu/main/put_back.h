#pragma once

#include <stdbool.h>

#include "slots.h"

// Puts a firmware that an update overwrote back into a slot, from its file in /inkswitch/ on the card, after the owner said yes.
// Only in a build with ISW_PUT_BACK.

typedef enum {
    PUT_BACK_READY,   // the file is there, and begins like a firmware for this reader
    PUT_BACK_NO_FILE, // or no card, or none that can be read
    PUT_BACK_UNFIT,
} put_back_state_t;

// Looks at the card. The whole file is checked only later, because that takes long.
put_back_state_t put_back_look(int slot);

// The name of its file, without the folder, or "" if it can have none.
const char *put_back_file(void);

// Checks the file, asks, and writes it into `slot`. `last` is the slot that starts, which is not touched. Returns what to
// tell the owner. The slots have to be read again afterwards.
const char *put_back(int slot, int last, const slot_text_t text[2]);
