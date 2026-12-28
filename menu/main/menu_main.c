// The boot menu: what happens from its start until a firmware starts or the reader sleeps.
#include <stdio.h>

#include "esp_sleep.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "isw_crash.h"
#include "isw_menu.h"
#include "keys.h"
#include "panel/panel.h"
#include "screen/screen.h"
#include "slots.h"
#include "soc/rtc_cntl_reg.h"
#include "soc/soc.h"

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
    keys_wait_for_release();
    printf("menu: sleep\n");
    fflush(stdout);
    keys_wake_by_power();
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
    slots_named_t named;
    slots_look_at_otadata(&named);
    int last = named.last;

    // The loader's count of crashes, which it leaves for us. A choice begins a new one.
    bool crashes = isw_crash_too_many(REG_READ(RTC_CNTL_STORE0_REG));
    // The loader opens the menu by itself only after a reset by hand. These two are what ESP-IDF v5.5.5 makes of the
    // three reasons that it takes for one. So after any other, the slot used last did not start.
    esp_reset_reason_t reason = esp_reset_reason();
    bool by_hand = reason == ESP_RST_POWERON || reason == ESP_RST_USB;
    if (last < 0 || !usable[last]) {
        printf("menu: nothing to start\n");
    } else if (!by_hand) {
        const char *what = crashes ? "keeps crashing" : "does not start";
        printf("menu: %s %s\n", slots_label(last), what);
        snprintf(message, sizeof message, "%.20s %s.", text[last].name, what);
    } else if (named.unconfirmed >= 0) {
        printf("menu: the update in %s is not confirmed\n", slots_label(named.unconfirmed));
        snprintf(message, sizeof message, "An update did not say it works.");
    } else if (slots_displaced()) {
        printf("menu: \"%s\" was overwritten\n", slots_displaced());
        snprintf(message, sizeof message, "%.20s was overwritten.", slots_displaced());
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
