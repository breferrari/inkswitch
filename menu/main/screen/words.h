#pragma once

#include "isw_why.h"
#include "slots.h"

#define WORDS_ROOM 80 // two lines of what fits on the screen

// What the menu tells the owner, in up to two lines, and the same for the log. Writes nothing to the log if there is
// nothing to tell.
void words_for(isw_why_t why, const isw_seen_t *seen, const slot_text_t text[2], char message[WORDS_ROOM]);
