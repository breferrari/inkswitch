#pragma once

#include <stdbool.h>

#include "isw_tap.h"

// The touch chip of the reader. The profile names the file that has it.

// False if none answers.
bool chip_open(void);

// What the chip has seen since the call before, and where, held upright. False if it did not answer.
bool chip_look(isw_finger_t *finger, int *x, int *y);

// Leaves the bus free and the pins as a reset does. Does nothing if it is not open.
void chip_close(void);
