// The X4 Classic of the emulator. It is the one ESP32-S3 machine there that can have an SSD1677. Only for the tests.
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
