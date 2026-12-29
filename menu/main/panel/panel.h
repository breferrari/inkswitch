#pragma once

#include <stdbool.h>
#include <stdint.h>

// One frame: rows of the panel, which is wider than high. A 1 is white, and the first pixel is the highest bit.
#define PANEL_WIDTH 800
#define PANEL_HEIGHT 480
#define PANEL_ROW (PANEL_WIDTH / 8)

// Asks the panel which controller it has. False if it is none that this file can drive: then nothing is shown.
bool panel_open(void);

// Returns when the frame is on the glass. The first one drives every pixel, the later ones only what changed.
// False if there is no panel, or it hangs. Then no later frame is shown either, and the frame may still be read.
bool panel_show(const uint8_t frame[PANEL_HEIGHT * PANEL_ROW]);

// Takes the high voltage off the panel. The picture stays. It needs a reset afterwards, which every firmware gives it.
void panel_close(void);
