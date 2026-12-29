#pragma once

#include <stdbool.h>
#include <stdint.h>

// Taps on the rows of the menu. The buttons do all of it too: without a touch chip that answers, nothing here does anything.

void touch_open(void);

// Forgets what the finger did until now, and gives up one that is down. For a picture that was not there when it came.
void touch_forget(void);

// The slot that was tapped, or -1. `passed_ms` is the time since the call before.
int touch_row(uint32_t passed_ms);

// Before a firmware starts, or the reader sleeps.
void touch_close(bool asleep);
