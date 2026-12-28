#pragma once

#include <stdbool.h>

// The two slots, and what inkswitch keeps about them: otadata, which the loader goes by, and the record.

typedef struct {
    char name[33];
    char version[33]; // empty if it is not known
} slot_text_t;

// Reads the record and both images. `text` is what to call each one, and `usable` whether it can be started.
void slots_open(slot_text_t text[2], bool usable[2]);

// The slot that otadata names, or -1.
int slots_last(void);

// Makes `slot` the one that starts from now on. `last` is what slots_last() said. Writes only what this changes, and
// nothing if the image is damaged: then it is false.
bool slots_choose(int slot, int last);

// The name of the slot's partition, for the log.
const char *slots_label(int slot);
