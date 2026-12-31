// The boot menu: what happens from its start until a firmware starts or the reader sleeps.
#include <stdio.h>

#include "esp_sleep.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "isw_crash.h"
#include "isw_menu.h"
#include "isw_why.h"
#include "keys.h"
#include "panel/panel.h"
#include "screen/screen.h"
#include "screen/words.h"
#include "slots.h"
#include "touch/touch.h"
#ifdef ISW_CARD_TRIAL
#include "card_trial.h"
#endif
#ifdef ISW_PUT_BACK
#include "put_back.h"
#endif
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
    touch_close(false);
    keys_wait_for_release();
    printf("menu: start %s\n", slots_label(slot));
    fflush(stdout);
    esp_restart();
}

static void sleep_until_power(void)
{
    panel_close();
    touch_close(true);
    keys_wait_for_release();
    printf("menu: sleep\n");
    fflush(stdout);
    keys_wake_by_power();
    esp_deep_sleep_start();
}

#ifdef ISW_PUT_BACK
// Looks for a firmware to put back, and gives the menu a row for it. The slot to write, or -1. If `tells`, the message is about
// that firmware, and gets what the owner can do. The card is not touched if nothing is missing.
static int offer(isw_menu_t *menu, const slots_named_t *named, bool fails, bool tells, char message[WORDS_ROOM])
{
    int slot = slots_to_put_back(menu->usable, named, fails);
    if (slot < 0) return -1;
    put_back_state_t state = put_back_look(slot);
    menu->third = state == PUT_BACK_READY;
    if (menu->third) printf("menu: \"%s\" can be put back into %s\n", slots_displaced(), slots_label(slot));
    else if (tells) words_for_missing(put_back_file(), state == PUT_BACK_UNFIT, message);
    return menu->third ? slot : -1;
}
#endif

void app_main(void)
{
    static slot_text_t text[2];
    static char message[WORDS_ROOM];
    bool usable[2];
    isw_menu_t menu;

    // The installer finds the model in the image by these words: another one has other pins. installer/core/src/list.rs has them too.
    printf("inkswitch boot menu for the " ISW_MODEL "\n");
    keys_open();
#ifdef ISW_CARD_TRIAL
    card_trial();
#endif
    slots_open(text, usable);
#ifdef ISW_PUT_BACK
    slots_settle(text, usable);
#endif
    slots_named_t named;
    slots_look_at_otadata(&named);
    int last = named.last;

    // The loader's count of crashes, which it leaves for us. A choice begins a new one.
    bool crashes = isw_crash_too_many(REG_READ(RTC_CNTL_STORE0_REG));
    // The loader opens the menu by itself only after a reset by hand. These two are what ESP-IDF v5.5.5 makes of the
    // three reasons that it takes for one. So after any other, the slot used last did not start.
    esp_reset_reason_t reason = esp_reset_reason();
    bool by_hand = reason == ESP_RST_POWERON || reason == ESP_RST_USB;
    isw_seen_t seen = {.usable = {usable[0], usable[1]}, .last = last, .unconfirmed = named.unconfirmed,
                       .by_hand = by_hand, .crashes = crashes, .undone = named.undone, .went_back = named.went_back,
                       .displaced = slots_displaced() != NULL};
    isw_why_t why = isw_menu_why(&seen);
    words_for(why, &seen, text, message);
    isw_menu_begin(&menu, usable, last, by_hand);
#ifdef ISW_PUT_BACK
    bool fails = !by_hand || crashes;
    int missing = offer(&menu, &named, fails, why == ISW_WHY_DISPLACED, message);
#endif

    bool visible = panel_open() && panel_show(screen_draw(&menu, text, last, slots_displaced(), message));
    printf("menu: shown\n");
    if (visible && (why == ISW_WHY_UNDONE || why == ISW_WHY_WENT_BACK)) slots_told();
    keys_wait_for_release(); // of the hand that started the reader
    // After the picture, so that it does not come later for it. And a finger counts only while a picture shows the rows.
    bool tappable = visible;
    if (visible) touch_open();
    touch_forget();
    printf("menu: ready\n");

    for (TickType_t before = xTaskGetTickCount();;) {
        // Without a picture nobody can know what a key would do.
        isw_key_t key = keys_next();
        if (!visible) key = ISW_KEY_NONE;
        TickType_t now = xTaskGetTickCount();
        uint32_t passed = pdTICKS_TO_MS(now - before);
        isw_do_t todo = isw_menu_step(&menu, key, passed);
        int row = touch_row(passed);
        if (tappable && key == ISW_KEY_NONE && todo == ISW_DO_NOTHING) todo = isw_menu_tap(&menu, row);
        before = now;

        if (todo == ISW_DO_START) {
            int slot = menu.at;
            snprintf(message, sizeof message, "Starting %.20s ...", text[slot].name);
            menu.counting = false;
            panel_show(screen_draw(&menu, text, last, slots_displaced(), message));
            start(slot, last);
            usable[slot] = false;
            snprintf(message, sizeof message, "%.20s cannot start.", text[slot].name);
            isw_menu_begin(&menu, usable, last, by_hand);
#ifdef ISW_PUT_BACK
            missing = offer(&menu, &named, fails || slot == last, false, message);
#endif
            todo = ISW_DO_DRAW;
        }
#ifdef ISW_PUT_BACK
        if (todo == ISW_DO_PUT_BACK) {
            snprintf(message, sizeof message, "%s", put_back(missing, last, text));
            slots_open(text, usable);
            slots_settle(text, usable);
            isw_menu_begin(&menu, usable, last, by_hand);
            menu.counting = false; // the owner is here
            missing = offer(&menu, &named, fails, false, message);
            before = xTaskGetTickCount();
            todo = ISW_DO_DRAW;
        }
#endif
        if (todo == ISW_DO_SLEEP) {
            panel_show(screen_draw(&menu, text, last, slots_displaced(), "Asleep. Power wakes it."));
            sleep_until_power();
        }
        if (todo == ISW_DO_DRAW) {
            // If the panel hangs here, the keys go on: the owner saw the rows, and may need the other firmware.
            tappable = panel_show(screen_draw(&menu, text, last, slots_displaced(), message)) && visible;
            printf("menu: at %d\n", menu.at);
            touch_forget();
        }
        if (key != ISW_KEY_NONE) keys_wait_for_release();
    }
}
