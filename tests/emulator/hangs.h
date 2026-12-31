// A reader whose panel says that it is busy for as long as Left is held. Only for the tests.
#pragma once
#include ISW_PINS_FILE
#undef ISW_PIN_BUSY
#define ISW_PIN_BUSY ISW_PIN_PREVIOUS
