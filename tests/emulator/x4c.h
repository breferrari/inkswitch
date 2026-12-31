// The X4 Pro's menu app on the wires of the emulator's X4C, which can have an SSD1677 where its X4 Pro cannot. Only for the
// tests of the X4 Pro. The app for an X4C is made from the profile of that one.
#pragma once
#include "../../profiles/xteink-x4-pro/pins.h"
#undef ISW_PIN_DC
#undef ISW_PIN_RESET
#undef ISW_PIN_BUSY
// It has no touch chip, and the X4 Pro's interrupt pin is the reset of its panel.
#undef ISW_PIN_TOUCH_INT
#define ISW_PIN_TOUCH_INT 15
#define ISW_PIN_DC 14
#define ISW_PIN_RESET 10
#define ISW_PIN_BUSY 18
