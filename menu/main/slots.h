#pragma once

#include <stdbool.h>

// The two slots, and what inkswitch keeps about them: otadata, which the loader goes by, and the record.

typedef struct {
    char name[33];
    char version[33]; // empty if it is not known
} slot_text_t;

// Reads the record and both images. `text` is what to call each one, and `usable` whether it can be started.
void slots_open(slot_text_t text[2], bool usable[2]);

typedef struct {
    int last;        // the slot that the loader starts if nobody chooses, or -1
    int unconfirmed; // the slot of an update that was started once and did not say that it works, or -1
    bool undone;     // an update was undone, and the owner has not heard of it
    bool went_back;  // the firmware did that itself
} slots_named_t;

// What otadata says.
void slots_look_at_otadata(slots_named_t *named);

// The owner has seen that an update was undone. Writes the record, so that it is said once.
void slots_told(void);

// The name of the firmware that an update overwrote, or NULL.
const char *slots_displaced(void);

// Makes `slot` the one that starts from now on. `last` is the one of slots_look_at_otadata(). Writes only what this changes, and
// nothing if the image is damaged: then it is false.
bool slots_choose(int slot, int last);

// The name of the slot's partition, for the log.
const char *slots_label(int slot);
