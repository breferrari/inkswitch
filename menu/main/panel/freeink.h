#pragma once

#include <stdbool.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef enum { FREEINK_UC8179, FREEINK_UC8279, FREEINK_SSD1677 } freeink_panel_t;

// Each of them may wait for a panel without an end: the SDK has no limit for the UC panels. Not for the task of the menu.
bool freeink_begin(freeink_panel_t panel, uint8_t variant);
void freeink_show(const uint8_t *frame, bool whole);
void freeink_end(void);

#ifdef __cplusplus
}
#endif
