#pragma once

#include <stdbool.h>
#include <stdint.h>

// One kind of panel controller. A new one is a file of its own and a line in the list of panel.c.
typedef struct {
    const char *name;
    int busy_level; // of the BUSY line while the panel works
    bool (*knows)(const uint8_t answer[5]); // whether the answer to command 0x70 is that of this controller
    void (*begin)(void);                    // after a reset
    void (*show)(const uint8_t *frame, bool whole); // `whole` drives every pixel, else only what changed
    void (*close)(void);                    // takes the high voltage off, and puts the controller to sleep
} controller_t;

extern const controller_t uc8179, uc8279, ssd1677;
