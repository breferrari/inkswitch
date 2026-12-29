#pragma once

#include "isw_image.h"

// Whether the firmware in a file is whole, before anything is erased for it. The rule is the installer's: the chip, the
// checksum, the hash if there is one, and nothing behind the image but 0xFF. As there, the chip's revisions and the segments'
// addresses are not looked at. Only the loader does that.

// SHA-256, from whoever has it. One at a time.
typedef struct {
    void (*begin)(void *context);
    void (*add)(void *context, const void *bytes, size_t length);
    void (*end)(void *context, uint8_t out[32]);
    void *context;
} isw_hash_t;

// Files and flash are read in pieces of this many bytes.
#define ISW_PIECE 4096u

typedef enum {
    ISW_WHOLE,
    ISW_WHOLE_NO_FIRMWARE, // no app image
    ISW_WHOLE_DAMAGED,     // cut short, or a wrong checksum or hash
    ISW_WHOLE_OTHER_CHIP,
    ISW_WHOLE_TOO_LONG, // for its slot
    ISW_WHOLE_MORE,     // something is behind the image
    ISW_WHOLE_UNREADABLE,
    ISW_WHOLE_ANOTHER, // whole, and not the one that was asked for
} isw_whole_t;

// What tells two whole images apart.
typedef struct {
    uint32_t length; // with the hash that the image carries
    uint32_t hashed; // how many of these bytes are in `hash`: all, but the hash that it carries
    uint8_t hash[32];
} isw_sum_t;

// `piece` has room for ISW_PIECE bytes, and is aligned to 4. `sum` is set only for ISW_WHOLE.
isw_whole_t isw_whole_file(isw_read_t read, void *context, uint32_t file_size, uint32_t slot_size, uint16_t chip,
                           const isw_hash_t *hash, uint8_t *piece, isw_sum_t *sum);

// Whether the image that `read` gives is the one with this sum. Its first ISW_PIECE bytes are taken from `first`, and not read.
bool isw_whole_same(isw_read_t read, void *context, const isw_sum_t *sum, const isw_hash_t *hash, const uint8_t *first,
                    uint8_t *piece);
