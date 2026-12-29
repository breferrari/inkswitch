// The SDK's display behind three C functions. The only C++ of the menu app.
#include "freeink.h"

#include <EInkDisplay.h>
#include <string.h>

#include "panel.h"
#include ISW_BOARD_FILE

using BoardConfig::DisplayController;

static EInkDisplay display(0, 0, 0, 0, 0, 0); // its constructor touches no hardware

bool freeink_begin(freeink_panel_t panel, uint8_t variant)
{
    static const DisplayController controllers[] = {DisplayController::UC8179, DisplayController::UC8279,
                                                    DisplayController::SSD1677};
    BoardConfig::ACTIVE.displayController = controllers[panel];
    BoardConfig::ACTIVE.displayControllerVariant = panel == FREEINK_SSD1677 ? 0 : variant;

    // One home for the pins: profiles/.
    auto &pins = BoardConfig::ACTIVE.display;
    pins.sclk = ISW_PIN_SCLK;
    pins.mosi = ISW_PIN_MOSI;
    pins.cs = ISW_PIN_CS;
    pins.dc = ISW_PIN_DC;
    pins.rst = ISW_PIN_RESET;
    pins.busy = ISW_PIN_BUSY;
    display.begin();
    return display.getFrameBuffer(); // from the heap: this build has no PSRAM
}

void freeink_show(const uint8_t *frame, bool whole)
{
    memcpy(display.getFrameBuffer(), frame, PANEL_HEIGHT * PANEL_ROW);
    display.displayBuffer(whole ? EInkDisplay::FULL_REFRESH : EInkDisplay::FAST_REFRESH);
}

void freeink_end(void)
{
    display.deepSleep();
}
