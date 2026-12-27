#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// What an app image says about itself. Nothing is guessed: many firmwares do not name themselves, and carry the name and
// the version of a library they are built with.

// Copies `len` bytes at `offset` of the image to `out`. False if it cannot. All three are multiples of 4, as reading
// flash wants it, and an image is read in at most 19 calls.
typedef bool (*isw_read_t)(void *context, uint32_t offset, void *out, size_t len);

typedef enum {
    ISW_IMAGE_NONE,       // no app image: erased, something else, or not readable
    ISW_IMAGE_BROKEN,     // begins like one, but does not end inside its slot
    ISW_IMAGE_NO_DETAILS, // whole, without an app description
    ISW_IMAGE_OK,
} isw_image_state_t;

typedef struct {
    uint16_t chip;      // as the image header numbers them: 9 is an ESP32-S3
    char name[33];      // empty without an app description
    char version[33];   // the same
    uint32_t length;    // with the checksum and the SHA-256, and without a signature behind them
    bool has_sha256;
    uint8_t sha256[32]; // the one that the image carries, not checked: a damaged image keeps it
} isw_image_t;

// `slot_size` is how many bytes the image may have. `image` is all zero unless the state is NO_DETAILS or OK.
isw_image_state_t isw_image_read(isw_read_t read, void *context, uint32_t slot_size, isw_image_t *image);
