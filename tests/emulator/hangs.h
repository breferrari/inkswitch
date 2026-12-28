// An X4 Pro whose panel says that it is busy for as long as Left is held. Only for the tests.
#pragma once
#include "../../profiles/xteink-x4-pro/pins.h"
#undef ISW_PIN_BUSY
#define ISW_PIN_BUSY ISW_PIN_PREVIOUS
