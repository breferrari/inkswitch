#pragma once

#include <stdint.h>

#include "isw_record.h"

// Which update was undone, and whether the owner was told. An update has its trial: if it is not confirmed, ESP-IDF's loader
// goes back to the firmware from before and writes "aborted" into its entry of otadata. A firmware that goes back by its
// own call leaves "invalid". Such an entry stays until the next update, which may have the same sequence.
//
// The record remembers what was told, in otadata_seen: the sequence of an entry that was undone and told, and
// ISW_NOT_TOLD for every other entry, also for one that counts, because it may still be undone later.
#define ISW_NOT_TOLD 0xFFFFFFFFu // the sequence of an empty entry, too

typedef enum {
    ISW_ENTRY_NONE,    // empty, or damaged
    ISW_ENTRY_COUNTS,  // on trial or not
    ISW_ENTRY_ABORTED,
    ISW_ENTRY_INVALID,
} isw_entry_state_t;

typedef struct {
    isw_entry_state_t state;
    uint32_t sequence;
} isw_entry_t;

// The entry of an update that was undone: one that was started after the entry that counts. -1 if there is none.
int isw_undone_entry(const isw_entry_t entries[2]);

// Whether `entry`, which may be -1, is news to the owner.
bool isw_undone_is_news(const isw_record_t *record, const isw_entry_t entries[2], int entry);

// Brings the record in line with otadata, before it is written. `told` is the entry that the owner has just seen the
// message of, or -1. One that is news and not told stays news.
void isw_undone_keep(isw_record_t *record, const isw_entry_t entries[2], int told);

// Whether the record keeps an update as told whose entry is not an undone one any more, as when the same file is tried once
// more. Then it has to be written now: the entry may be undone again, with the same sequence.
bool isw_undone_is_over(const isw_record_t *record, const isw_entry_t entries[2]);

// Another image is in `slot` now, so what was told of an update there was of another one.
void isw_undone_forget(isw_record_t *record, int slot);
