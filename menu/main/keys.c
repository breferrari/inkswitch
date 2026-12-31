#include "keys.h"

#include <stdbool.h>

#include "driver/gpio.h"
#include "driver/rtc_io.h"
#include "esp_sleep.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include ISW_BOARD_FILE

#define TICK_MS 20
#define STUCK_MS (10 * 1000) // a key that is down for so long does not hold the reader up
#define NOTHING (-1)

// Which key has which job is the profile's. More than one may have the same.
static const struct {
    int pin;
    isw_key_t job;
} keys[] = {ISW_KEYS};
#define COUNT ((int)(sizeof keys / sizeof *keys))

static int stuck = NOTHING; // it counts for nothing until it was up once

void keys_open(void)
{
    // A firmware holds pins at their level for its sleep, and that outlives the wake. This may run right after one.
    gpio_deep_sleep_hold_dis();
    gpio_config_t pins = {.mode = GPIO_MODE_INPUT, .pull_up_en = GPIO_PULLUP_ENABLE};
    for (int i = 0; i < COUNT; i++) {
        gpio_hold_dis(keys[i].pin);
        pins.pin_bit_mask |= 1ULL << keys[i].pin;
    }
    gpio_config(&pins);
}

// Its place in the list.
static int held(void)
{
    int found = NOTHING;
    for (int i = 0; i < COUNT; i++) {
        bool down = !gpio_get_level(keys[i].pin);
        if (!down && i == stuck) stuck = NOTHING;
        if (down && i != stuck && found == NOTHING) found = i;
    }
    return found;
}

void keys_wait_for_release(void)
{
    for (int up = 0, waited = 0; up < 3; waited += TICK_MS) {
        if (waited >= STUCK_MS) {
            stuck = held();
            return;
        }
        vTaskDelay(pdMS_TO_TICKS(TICK_MS));
        up = held() == NOTHING ? up + 1 : 0;
    }
}

isw_key_t keys_next(void)
{
    int key = held();
    vTaskDelay(pdMS_TO_TICKS(TICK_MS));
    return key != NOTHING && key == held() ? keys[key].job : ISW_KEY_NONE;
}

void keys_wake_by_power(void)
{
    esp_sleep_pd_config(ESP_PD_DOMAIN_RTC_PERIPH, ESP_PD_OPTION_ON); // for the pull-up
    rtc_gpio_pullup_en(ISW_PIN_POWER);
    rtc_gpio_pulldown_dis(ISW_PIN_POWER);
    // With Power stuck the reader would wake at once, for ever. Reset still wakes it.
    if (gpio_get_level(ISW_PIN_POWER)) esp_sleep_enable_ext1_wakeup_io(1ULL << ISW_PIN_POWER, ESP_EXT1_WAKEUP_ANY_LOW);
}
