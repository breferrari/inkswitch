#pragma once

#include "isw_image.h"
#include "isw_record.h"

// When the menu may put a firmware back that an update overwrote, and what the record says while it does.
//
// The record gets the name of the firmware for its slot before the image's header is written, and goes on saying that it is
// missing. So an image that is whole after a cut has its own name, and one that is not is still offered. The record says
// that nothing is missing once the slot was seen to be whole.

typedef struct {
    bool ours;      // the record was found, and is not one of a later version
    bool usable[2]; // an image is there, and not known to be damaged
    int last;       // the slot that starts without a choice, or -1
    bool fails;     // that one has just failed to start, or crashed too often
    bool on_trial;  // an update is not confirmed, started or not: the loader may go back to the other slot
} isw_put_back_t;

// The slot to write, or -1 if it is not offered. It is never the slot that starts, and holds nothing that would be lost: it
// is empty or damaged, or has the firmware of the same name that the update left.
int isw_put_back_slot(const isw_record_t *record, const isw_put_back_t *now);

// The slot that the record gives to the firmware that is missing, or -1.
int isw_put_back_begun(const isw_record_t *record);

// Before the header is written: what the slot will hold.
void isw_put_back_name(isw_record_t *record, int slot, const isw_identity_t *is);

typedef enum {
    ISW_COPY_SAME,
    ISW_COPY_ANOTHER,
    ISW_COPY_UNKNOWN, // the file or the firmware that was there has no SHA-256, or the record is from before it was kept
} isw_copy_t;

// Whether the image is the one that was overwritten, by the SHA-256 that both carry. The caller has checked the image's own.
isw_copy_t isw_put_back_compare(const isw_record_t *record, const isw_image_t *image);

// The slot is whole.
void isw_put_back_done(isw_record_t *record);

// The name of the firmware's file on the card, without a folder. Empty if there is none for this name.
#define ISW_FILE_NAME_ROOM 36
void isw_put_back_file(const char name[32], char out[ISW_FILE_NAME_ROOM]);
