#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// One file on the card, to read. The card is never written: the code for it is not in the program.

typedef enum {
    CARD_OPEN,
    CARD_NONE,       // no card answers
    CARD_UNREADABLE, // no file system that this reads
    CARD_NO_FILE,
} card_state_t;

// Gives power to the card and opens a file, such as "/inkswitch/name.bin". `size` is set for CARD_OPEN.
card_state_t card_open(const char *path, uint32_t *size);

// Copies `length` bytes at `offset` of the open file, as isw_read_t has it. `context` is not used.
bool card_read(void *context, uint32_t offset, void *out, size_t length);

// Takes the power from the card again. For every state that card_open() gave.
void card_close(void);
