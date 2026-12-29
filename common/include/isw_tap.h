#pragma once

#include <stdbool.h>
#include <stdint.h>

// When a finger on the screen is a tap: it comes down, stays about where it is, and is lifted soon. It counts at the lift, so
// that the firmware that starts does not get the finger.

#define ISW_TAP_MS 1000 // longer is a hand that holds the reader
#define ISW_TAP_MOVE 40 // further is a slide

typedef enum {
    ISW_FINGER_SAME, // nothing new. A chip may say so for as long as a finger lies still
    ISW_FINGER_DOWN,
    ISW_FINGER_UP,
} isw_finger_t;

typedef struct {
    bool down;
    bool spoiled; // it is no tap any more, however it ends
    int x, y;     // where it came down
    uint32_t ms;  // since then
} isw_tap_t;

// `there` is a finger that was down before anybody could have meant it. It counts for nothing.
void isw_tap_begin(isw_tap_t *tap, bool there);

// True if a tap ended now, at x and y of `tap`. `passed_ms` is the time since the call before.
bool isw_tap_step(isw_tap_t *tap, isw_finger_t finger, int x, int y, uint32_t passed_ms);
