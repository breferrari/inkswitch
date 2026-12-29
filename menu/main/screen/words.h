#pragma once

#include "isw_why.h"
#include "slots.h"

#define WORDS_ROOM 160 // four lines of what fits on the screen

// What to do about a firmware that was overwritten, if the menu cannot put it back now. `file` is the name that its file on the
// card has to have, or "". `unfit` is whether there is one that does not fit.
void words_for_missing(const char *file, bool unfit, char message[WORDS_ROOM]);

// What the menu tells the owner, in up to two lines, and the same for the log. Writes nothing to the log if there is
// nothing to tell.
void words_for(isw_why_t why, const isw_seen_t *seen, const slot_text_t text[2], char message[WORDS_ROOM]);
