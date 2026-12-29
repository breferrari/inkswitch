#pragma once

#include <stdbool.h>

#include "esp_partition.h"
#include "isw_image.h"
#include "isw_put_back.h"
#include "isw_record.h"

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
    bool on_trial;   // an update is not confirmed, started or not: the loader may still go back to the other slot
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

// The rest is for putting back what an update overwrote. isw_put_back.h has the rules.

// After slots_open(): if the record gives a slot to the firmware that is missing, looks whether it is whole there. If so,
// nothing is missing any more, and the record is written. If not, the slot is damaged.
void slots_settle(slot_text_t text[2], bool usable[2]);

// The slot to write, or -1. `fails` is whether the slot used last has just failed.
int slots_to_put_back(const bool usable[2], const slots_named_t *named, bool fails);

// What the record will say of an image that is the missing firmware.
void slots_identity(isw_read_t read, void *context, const isw_image_t *image, isw_identity_t *is);

// Whether the image is the firmware that was overwritten.
isw_copy_t slots_compare(const isw_image_t *image);

// Whether a name inside an image is a library's and says nothing about the firmware.
bool slots_is_library(const char name[32]);

// Writes into the record what `slot` will hold.
bool slots_name(int slot, const isw_identity_t *is);

const esp_partition_t *slots_partition(int slot);

// The name of the slot's partition, for the log.
const char *slots_label(int slot);
