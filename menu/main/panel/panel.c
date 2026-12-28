#include "panel.h"

#include <stdio.h>
#include <string.h>

#include "controller.h"
#include "wires.h"

static const controller_t *const known[] = {&uc8179, &uc8279, &ssd1677};
static const controller_t *panel;
static bool drawn;

// Command 0x70 gives 0, a byte that is 0 on the readers the SDK saw and 0x0F in the emulator, and the id of the panel.
static const controller_t *which(const uint8_t answer[5])
{
    for (size_t i = 0; i < sizeof known / sizeof *known; i++) {
        if (known[i]->knows(answer)) return known[i];
    }
    return NULL;
}

bool panel_open(void)
{
    wires_open();

    // One answer may be noise. Two that are equal are believed.
    uint8_t answer[5] = {0}, again[5] = {0};
    for (int tries = 0; tries < 3 && !panel; tries++) {
        wires_reset();
        wires_ask(0x70, answer, sizeof answer);
        wires_reset();
        wires_ask(0x70, again, sizeof again);
        if (memcmp(answer, again, sizeof answer) == 0) panel = which(answer);
    }
    printf("menu: panel %s, it says %02x %02x %02x %02x %02x\n", panel ? panel->name : "none that is known", answer[0],
           answer[1], answer[2], answer[3], answer[4]);
    wires_reset(); // whatever the question did to a controller that does not know it
    if (panel && !wires_start(panel->busy_level)) panel = NULL;
    if (panel) panel->begin();
    return panel;
}

void panel_show(const uint8_t frame[PANEL_HEIGHT * PANEL_ROW])
{
    if (panel) panel->show(frame, !drawn);
    drawn = true;
}

void panel_close(void)
{
    if (panel) panel->close();
    panel = NULL;
}
