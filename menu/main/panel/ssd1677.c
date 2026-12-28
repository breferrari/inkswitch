// The SSD1677. The commands, their order and their values are those of freeink-sdk, commit 4aee76c9:
// libs/display/FreeInkDisplay/src/driver/Ssd1677Driver.
// MIT License, Copyright (c) 2026 FreeInk; the text is in LICENSES/freeink-sdk.txt.
#include "controller.h"
#include "panel.h"
#include "wires.h"

static bool powered;

// It does not know the question and leaves the line alone, so five equal bytes are taken for it. That is a conclusion
// and not an answer: the SDK knows a UC8279 of another reader that is silent too.
static bool knows(const uint8_t answer[5])
{
    for (int i = 1; i < 5; i++) {
        if (answer[i] != answer[0]) return false;
    }
    return answer[0] == 0x00 || answer[0] == 0xFF;
}

static void plane(uint8_t code, const uint8_t *frame)
{
    COMMAND(0x11, 0x01);
    COMMAND(0x44, 0x00, 0x00, 0x1F, 0x03);
    COMMAND(0x45, 0xDF, 0x01, 0x00, 0x00);
    COMMAND(0x4E, 0x00, 0x00);
    COMMAND(0x4F, 0xDF, 0x01);
    wires_command(code, NULL, 0);
    wires_listen(true);
    wires_rows(frame, 0, 1, PANEL_HEIGHT);
    wires_listen(false);
}

static void begin(void)
{
    wires_command(0x12, NULL, 0);
    wires_ready();
    COMMAND(0x18, 0x80);
    COMMAND(0x0C, 0xAE, 0xC7, 0xC3, 0xC0, 0x80);
    COMMAND(0x01, 0xDF, 0x01, 0x02);
    COMMAND(0x3C, 0x80);
}

static void show(const uint8_t *frame, bool whole)
{
    plane(0x24, frame);
    if (whole) plane(0x26, frame);
    COMMAND(0x21, whole ? 0x40 : 0x00);
    COMMAND(0x3C, 0xC0);
    if (whole) COMMAND(0x1A, 0x5A);
    COMMAND(0x22, whole ? 0xD7 : 0xFC);
    wires_refresh(0x20);
    powered = !whole; // 0xD7 ends with the power off
    if (!whole) plane(0x26, frame);
}

static void close(void)
{
    if (powered) {
        COMMAND(0x3C, 0x80);
        COMMAND(0x22, 0x03);
        wires_command(0x20, NULL, 0);
        wires_wait_ms(200);
        wires_ready();
    }
    COMMAND(0x10, 0x03);
}

const controller_t ssd1677 = {"SSD1677", 1, knows, begin, show, close};
