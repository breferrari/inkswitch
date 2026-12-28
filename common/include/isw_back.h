#pragma once

#include "isw_whole.h"

// Writes a firmware from a file into a slot, in an order that leaves no slot that looks whole and is not. The file is checked
// before anything is erased. The first piece has the image's header, and is written last, after the rest was read back and
// compared. So after a cut before that the slot is empty for the menu and for the loader. A cut inside the last write
// leaves a header over a wrong hash or checksum, which the loader does not start.

// What is erased at a time. A slot is a multiple of it.
#define ISW_BLOCK 0x10000u

typedef struct {
    isw_read_t read_file;
    void *file;
    uint32_t file_size;

    isw_read_t read_slot;
    bool (*erase)(void *slot, uint32_t offset, uint32_t length);
    bool (*write)(void *slot, uint32_t offset, const void *bytes, uint32_t length);
    void *slot;
    uint32_t slot_size;

    uint16_t chip;
    const isw_hash_t *hash;
    uint8_t *first, *piece; // room for ISW_PIECE bytes each, aligned to 4
} isw_back_t;

typedef enum {
    ISW_BACK_DONE,
    ISW_BACK_REFUSED,    // nothing was erased
    ISW_BACK_UNREADABLE, // the file, after the check. The slot is empty from here on
    ISW_BACK_NOT_ERASED,
    ISW_BACK_NOT_WRITTEN,
    ISW_BACK_NOT_SAME, // what is in the slot is not what was checked
} isw_back_result_t;

// `why` says what is wrong with the file, and is ISW_WHOLE unless the result is REFUSED.
isw_back_result_t isw_back(const isw_back_t *job, isw_whole_t *why);
