// Runs the SDK's display in a task of its own. The SDK waits for a UC panel without an end, and the menu has to go on
// without a picture when the panel hangs: it is what opens when nothing else starts.
#include "panel.h"

#include <stdio.h>

#include "ask.h"
#include "freertos/FreeRTOS.h"
#include "freertos/semphr.h"
#include "freertos/task.h"

#define LONGEST_MS 15000 // a whole refresh takes a few seconds
#define STACK 8192

typedef enum { BEGIN, SHOW, END } work_t;

static struct {
    TaskHandle_t task;
    SemaphoreHandle_t done;
    freeink_panel_t panel;
    uint8_t variant;
    const uint8_t *frame;
    bool drawn, good;
} own;

static void works(void *unused)
{
    for (;;) {
        uint32_t work;
        xTaskNotifyWait(0, 0, &work, portMAX_DELAY);
        if (work == BEGIN) own.good = freeink_begin(own.panel, own.variant);
        if (work == SHOW) freeink_show(own.frame, !own.drawn);
        if (work == END) freeink_end();
        xSemaphoreGive(own.done);
    }
}

// After a work that did not end, no other is given to the task, and it is left where it waits. Until
// the restart the bus is its own.
static bool do_it(work_t work)
{
    if (!own.task) return false;
    xTaskNotify(own.task, work, eSetValueWithOverwrite);
    if (xSemaphoreTake(own.done, pdMS_TO_TICKS(LONGEST_MS))) return true;
    printf("menu: the panel hangs\n");
    own.task = NULL;
    return false;
}

bool panel_open(void)
{
    if (!ask_panel(&own.panel, &own.variant)) return false;
    own.done = xSemaphoreCreateBinary();
    if (!own.done || xTaskCreate(works, "panel", STACK, NULL, uxTaskPriorityGet(NULL), &own.task) != pdPASS) return false;
    if (do_it(BEGIN) && own.good) return true;
    own.task = NULL;
    return false;
}

bool panel_show(const uint8_t frame[PANEL_HEIGHT * PANEL_ROW])
{
    own.frame = frame;
    if (!do_it(SHOW)) return false;
    return own.drawn = true;
}

void panel_close(void)
{
    do_it(END);
    own.task = NULL;
}
