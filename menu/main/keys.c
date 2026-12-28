#include "keys.h"

#include <stddef.h>
#include <stdbool.h>

#include "driver/gpio.h"
#include "driver/rtc_io.h"
#include "esp_sleep.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include ISW_BOARD_FILE

#define TICK_MS 20
#define STUCK_MS (10 * 1000) // a key that is down for so long does not hold the reader up
#define KEYS (1ULL << ISW_PIN_PREVIOUS | 1ULL << ISW_PIN_NEXT | 1ULL << ISW_PIN_POWER)

void keys_open(void)
{
    // A firmware holds pins at their level for its sleep, and that outlives the wake. This may run right after one.
    gpio_deep_sleep_hold_dis();
    gpio_hold_dis(ISW_PIN_PREVIOUS);
    gpio_hold_dis(ISW_PIN_NEXT);
    gpio_hold_dis(ISW_PIN_POWER);
    gpio_config_t pins = {.pin_bit_mask = KEYS, .mode = GPIO_MODE_INPUT, .pull_up_en = GPIO_PULLUP_ENABLE};
    gpio_config(&pins);
}

static const struct {
    int pin;
    isw_key_t key;
} keys[] = {
    {ISW_PIN_POWER, ISW_KEY_SELECT}, {ISW_PIN_NEXT, ISW_KEY_NEXT}, {ISW_PIN_PREVIOUS, ISW_KEY_PREVIOUS},
};
static isw_key_t stuck = ISW_KEY_NONE; // it counts for nothing until it was up once

static isw_key_t key_held(void)
{
    isw_key_t held = ISW_KEY_NONE;
    for (size_t i = 0; i < sizeof keys / sizeof *keys; i++) {
        bool down = !gpio_get_level(keys[i].pin);
        if (!down && keys[i].key == stuck) stuck = ISW_KEY_NONE;
        if (down && keys[i].key != stuck && held == ISW_KEY_NONE) held = keys[i].key;
    }
    return held;
}

void keys_wait_for_release(void)
{
    for (int up = 0, waited = 0; up < 3; waited += TICK_MS) {
        if (waited >= STUCK_MS) {
            stuck = key_held();
            return;
        }
        vTaskDelay(pdMS_TO_TICKS(TICK_MS));
        up = key_held() == ISW_KEY_NONE ? up + 1 : 0;
    }
}

isw_key_t keys_next(void)
{
    isw_key_t key = key_held();
    vTaskDelay(pdMS_TO_TICKS(TICK_MS));
    return key == key_held() ? key : ISW_KEY_NONE;
}

void keys_wake_by_power(void)
{
    esp_sleep_pd_config(ESP_PD_DOMAIN_RTC_PERIPH, ESP_PD_OPTION_ON); // for the pull-up
    rtc_gpio_pullup_en(ISW_PIN_POWER);
    rtc_gpio_pulldown_dis(ISW_PIN_POWER);
    // With Power stuck the reader would wake at once, for ever. Reset still wakes it.
    if (gpio_get_level(ISW_PIN_POWER)) esp_sleep_enable_ext1_wakeup_io(1ULL << ISW_PIN_POWER, ESP_EXT1_WAKEUP_ANY_LOW);
}
