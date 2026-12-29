#pragma once

#include <stdbool.h>

#include "isw_tap.h"

// The touch chip of the reader. The profile names the file that has it.

// False if none answers.
bool chip_open(void);

// What the chip has seen since the call before, and where, held upright. False if it did not answer.
bool chip_look(isw_finger_t *finger, int *x, int *y);

// Leaves the bus free and gives up the pins, also if the chip was never opened. The chip loses its power by that. `asleep`
// holds the power off through the deep sleep that follows, until chip_open or the next chip_close.
void chip_close(bool asleep);
