// The boot menu: what happens from its start until a firmware starts or the reader sleeps.
#include <stdio.h>

#include "esp_sleep.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "isw_menu.h"
#include "keys.h"
#include "panel/panel.h"
#include "screen/screen.h"
#include "slots.h"

// Returns only if the image cannot be started.
static void start(int slot, int last)
{
    if (!slots_choose(slot, last)) {
        printf("menu: %s cannot start\n", slots_label(slot));
        return;
    }
    panel_close();
    keys_wait_for_release();
    printf("menu: start %s\n", slots_label(slot));
    fflush(stdout);
    esp_restart();
}

static void sleep_until_power(void)
{
    panel_close();
    bool released = keys_wait_for_release();
    printf("menu: sleep\n");
    fflush(stdout);
    // With a key that is stuck the reader would wake at once, for ever. Reset still wakes it.
    if (released) keys_wake_by_power();
    esp_deep_sleep_start();
}

void app_main(void)
{
    static slot_text_t text[2];
    static char message[64];
    bool usable[2];
    isw_menu_t menu;

    printf("inkswitch boot menu\n");
    keys_open();
    slots_open(text, usable);
    int last = slots_last();

    // The loader opens the menu by itself only after a reset by hand. These two are what ESP-IDF v5.5.5 makes of the
    // three reasons that it takes for one. So after any other, the slot used last did not start.
    esp_reset_reason_t reason = esp_reset_reason();
    bool by_hand = reason == ESP_RST_POWERON || reason == ESP_RST_USB;
    if (last < 0 || !usable[last]) {
        printf("menu: nothing to start\n");
    } else if (!by_hand) {
        printf("menu: %s does not start\n", slots_label(last));
        snprintf(message, sizeof message, "%.20s does not start.", text[last].name);
    }
    isw_menu_begin(&menu, usable, last, by_hand);

    bool visible = panel_open();
    panel_show(screen_draw(&menu, text, last, message));
    printf("menu: shown\n");
    keys_wait_for_release(); // of the hand that started the reader
    printf("menu: ready\n");

    for (TickType_t before = xTaskGetTickCount();;) {
        // Without a picture nobody can know what a key would do.
        isw_key_t key = keys_next();
        if (!visible) key = ISW_KEY_NONE;
        TickType_t now = xTaskGetTickCount();
        isw_do_t todo = isw_menu_step(&menu, key, pdTICKS_TO_MS(now - before));
        before = now;

        if (todo == ISW_DO_START) {
            int slot = menu.at;
            snprintf(message, sizeof message, "Starting %.20s ...", text[slot].name);
            menu.counting = false;
            panel_show(screen_draw(&menu, text, last, message));
            start(slot, last);
            usable[slot] = false;
            snprintf(message, sizeof message, "%.20s cannot start.", text[slot].name);
            isw_menu_begin(&menu, usable, last, by_hand);
            todo = ISW_DO_DRAW;
        }
        if (todo == ISW_DO_SLEEP) {
            panel_show(screen_draw(&menu, text, last, "Asleep. Power wakes it."));
            sleep_until_power();
        }
        if (todo == ISW_DO_DRAW) {
            panel_show(screen_draw(&menu, text, last, message));
            printf("menu: at %d\n", menu.at);
        }
        if (key != ISW_KEY_NONE) keys_wait_for_release();
    }
}
