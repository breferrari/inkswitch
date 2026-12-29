#include "touch.h"

#include <stdbool.h>
#include <stdio.h>

#include "chip.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "isw_rows.h"
#include "isw_tap.h"

#define LOOK_MS 20
#define FAILS 5 // in a row, and the chip is not asked again

static bool open;
static int failed;
static isw_tap_t tap;

static isw_finger_t look(int *x, int *y)
{
    isw_finger_t finger;
    if (chip_look(&finger, x, y)) {
        failed = 0;
    } else if (++failed == FAILS) {
        printf("menu: the touch chip stopped answering\n");
        touch_close();
    }
    return finger;
}

void touch_open(void)
{
    open = chip_open();
    failed = 0;
    if (!open) printf("menu: no touch chip answers\n");
}

void touch_forget(void)
{
    int x = 0, y = 0;
    isw_finger_t finger = ISW_FINGER_SAME;
    // The first report may be an old one. The two after it tell whether a finger is there now.
    for (int i = 0; open && i < 3; i++) {
        isw_finger_t now = look(&x, &y);
        if (now != ISW_FINGER_SAME) finger = now;
        vTaskDelay(pdMS_TO_TICKS(LOOK_MS));
    }
    isw_tap_begin(&tap, finger == ISW_FINGER_DOWN);
}

int touch_row(uint32_t passed_ms)
{
    int x = 0, y = 0;
    if (!open || !isw_tap_step(&tap, look(&x, &y), x, y, passed_ms)) return -1;
    printf("menu: tap at %d,%d\n", tap.x, tap.y);
    return isw_row_at(tap.x, tap.y);
}

void touch_close(void)
{
    if (open) chip_close();
    open = false;
}
