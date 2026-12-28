// The UC8179. The commands, their order and their values are those of freeink-sdk, commit 4aee76c9:
// libs/display/FreeInkDisplay/src/driver/Uc8179Driver.
// MIT License, Copyright (c) 2026 FreeInk; the text is in LICENSES/freeink-sdk.txt.
#include <string.h>

#include "controller.h"
#include "panel.h"
#include "wires.h"

// It scans 600 gates, of which 480 are on the glass. The hidden ones come last, and the rows run backwards.
#define HIDDEN_GATES 120

static bool powered;

static bool knows(const uint8_t answer[5])
{
    static const uint8_t ids[] = {0x01, 0x40};
    return answer[0] == 0 && memchr(ids, answer[2], sizeof ids);
}

// A plane without a frame is white.
static void plane(uint8_t code, const uint8_t *frame)
{
    wires_command(code, NULL, 0);
    wires_listen(true);
    wires_rows(frame, PANEL_HEIGHT - 1, -1, PANEL_HEIGHT);
    wires_rows(NULL, 0, 0, HIDDEN_GATES);
    wires_listen(false);
}

static void begin(void)
{
    COMMAND(0x00, 0x3F, 0x48);
    COMMAND(0x61, 0x03, 0x20, 0x02, 0x58); // 800 x 600
    COMMAND(0x65, 0x00, 0x00, 0x00, 0x00);
    COMMAND(0x03, 0x00);
    COMMAND(0x30, 0x06);
    COMMAND(0x06, 0x25, 0x25, 0x3C, 0x25);
    COMMAND(0xE1, 0x02);
    COMMAND(0xE3, 0x22);
}

static void show(const uint8_t *frame, bool whole)
{
    plane(0x13, frame);
    if (whole) plane(0x10, NULL);

    COMMAND(0x50, 0x29, 0x07);
    COMMAND(0xE0, 0x02);
    COMMAND(0xE5, whole ? 0x1E : 0x5A);
    COMMAND(0x00, 0x1F, 0x48);
    if (!whole) {
        COMMAND(0x03, 0x00);
        COMMAND(0xE1, 0x02);
    }
    if (!powered) {
        wires_command(0x04, NULL, 0);
        wires_ready();
        COMMAND(0x82, 0x14);
        powered = true;
    }
    if (!whole) wires_command(0x91, NULL, 0);
    wires_refresh(0x12);
    if (!whole) wires_command(0x92, NULL, 0);
    COMMAND(0x50, 0xA9, 0x07);
    plane(0x10, frame); // what the next frame is compared with
}

static void close(void)
{
    if (powered) {
        wires_command(0x02, NULL, 0);
        wires_ready();
    }
    COMMAND(0x07, 0xA5);
}

const controller_t uc8179 = {"UC8179", 0, knows, begin, show, close};
