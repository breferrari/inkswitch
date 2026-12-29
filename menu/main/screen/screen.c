#include "screen.h"

#include <stdio.h>
#include <string.h>

#include "font.h"
#include "panel/panel.h"

// Held upright: the panel's rows run from the bottom to the top of what the owner sees.
#define WIDTH PANEL_HEIGHT
#define EDGE 24
#define SLOT_TOP 140
#define SLOT_STEP 130
#define SLOT_HEIGHT 110

#define THIRD_TOP (SLOT_TOP + 2 * SLOT_STEP)
#define THIRD_HEIGHT 68
#define LINE_STEP 34

static uint8_t frame[PANEL_HEIGHT * PANEL_ROW];

static void dot(int x, int y, bool black)
{
    uint8_t *at = &frame[(WIDTH - 1 - x) * PANEL_ROW + y / 8], bit = 0x80 >> (y & 7);
    *at = black ? *at & ~bit : *at | bit;
}

static void box(int x, int y, int width, int height, bool black)
{
    for (int j = y; j < y + height; j++) {
        for (int i = x; i < x + width; i++) dot(i, j, black);
    }
}

typedef enum { SMALL = 12, LARGE = 16 } size_of_t; // the width of a letter. It is twice as high

// Cuts off what does not fit before `right`.
static void text(int x, int y, int right, size_of_t size, bool black, const char *what)
{
    for (; *what && x + (int)size <= right; what++, x += size) {
        int letter = *what < 32 || *what > 126 ? '?' - 32 : *what - 32;
        for (int j = 0; j < 2 * (int)size; j++) {
            uint16_t row = size == LARGE ? font32[letter][j] : font24[letter][j];
            for (int i = 0; i < (int)size; i++) {
                if (row >> (15 - i) & 1) dot(x + i, y + j, black);
            }
        }
    }
}

static void lines(int y, const char *what)
{
    for (const char *end; what; what = end ? end + 1 : NULL, y += LINE_STEP) {
        char line[40];
        end = strchr(what, '\n');
        snprintf(line, sizeof line, "%.*s", end ? (int)(end - what) : (int)sizeof line - 1, what);
        text(32, y, WIDTH - EDGE, SMALL, true, line);
    }
}

static void begin(const char *title, const char *keys)
{
    memset(frame, 0xFF, sizeof frame);
    text(32, 60, WIDTH - EDGE, LARGE, true, title);
    box(32, 104, WIDTH - 64, 2, true);
    box(32, 730, WIDTH - 64, 2, true);
    text(32, 746, WIDTH, SMALL, true, keys);
}

// An empty box, or a black one if it is marked.
static void row(int top, int height, bool marked)
{
    box(EDGE, top, WIDTH - 2 * EDGE, height, true);
    if (!marked) box(EDGE + 2, top + 2, WIDTH - 2 * EDGE - 4, height - 4, false);
}

const uint8_t *screen_page(const char *title, const char *what, const char *keys)
{
    begin(title, keys);
    lines(SLOT_TOP, what);
    return frame;
}

const uint8_t *screen_draw(const isw_menu_t *menu, const slot_text_t slot[2], int last, const char *missing,
                           const char *message)
{
    begin("Choose a firmware", "Left/Right: move   Power: select");

    for (int i = 0; i < 2; i++) {
        int top = SLOT_TOP + i * SLOT_STEP, right = WIDTH - 44;
        bool marked = i == menu->at && menu->usable[i];
        row(top, SLOT_HEIGHT, marked);
        text(44, top + 18, right, LARGE, !marked, slot[i].name);
        if (i == last) {
            right -= 9 * SMALL;
            text(right, top + 64, WIDTH, SMALL, !marked, "last used");
            right -= SMALL;
        }
        text(44, top + 64, right, SMALL, !marked, slot[i].version);
    }

    int below = 440;
    if (menu->third) {
        char put[40];
        bool marked = menu->at == ISW_MENU_THIRD;
        snprintf(put, sizeof put, "Put %.15s back", missing);
        row(THIRD_TOP, THIRD_HEIGHT, marked);
        text(44, THIRD_TOP + 18, WIDTH - 44, LARGE, !marked, put);
        below = THIRD_TOP + THIRD_HEIGHT + 30;
    }
    lines(below, message);
    if (menu->counting) {
        char counts[40];
        snprintf(counts, sizeof counts, "Starts the last used in %d seconds", ISW_MENU_START_MS / 1000);
        text(32, 690, WIDTH, SMALL, true, counts);
    }
    return frame;
}
