// Asks an 800x480 panel which controller it has. The SDK does not ask on this reader: it wants to be told. The commands
// and their order are those of freeink-sdk, commit 4aee76c9, libs/hardware/XteinkDetect.
// MIT License, Copyright (c) 2026 FreeInk; the text is in LICENSES/freeink-sdk.txt.
#include "ask.h"

#include <stdio.h>
#include <string.h>

#include "driver/gpio.h"
#include "esp_rom_sys.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include ISW_BOARD_FILE

#define OUTPUTS (1ULL << ISW_PIN_RAIL | 1ULL << ISW_PIN_DC | 1ULL << ISW_PIN_RESET | 1ULL << ISW_PIN_CS | \
                 1ULL << ISW_PIN_SCLK)
#define INPUTS (1ULL << ISW_PIN_BUSY | 1ULL << ISW_PIN_MOSI)

static void wait_ms(int ms)
{
    vTaskDelay(pdMS_TO_TICKS(ms) + 1);
}

static void reset(void)
{
    gpio_set_level(ISW_PIN_RESET, 1);
    wait_ms(10);
    gpio_set_level(ISW_PIN_RESET, 0);
    wait_ms(50);
    gpio_set_level(ISW_PIN_RESET, 1);
    wait_ms(50);
}

// Reads by hand, before the SDK has the pins: the panel answers on the line it is written on.
static void read_answer(uint8_t code, uint8_t *answer, int length)
{
    gpio_set_direction(ISW_PIN_MOSI, GPIO_MODE_OUTPUT);
    gpio_set_level(ISW_PIN_DC, 0);
    gpio_set_level(ISW_PIN_CS, 0);
    for (int bit = 7; bit >= 0; bit--) {
        gpio_set_level(ISW_PIN_MOSI, code >> bit & 1);
        esp_rom_delay_us(1);
        gpio_set_level(ISW_PIN_SCLK, 1);
        esp_rom_delay_us(1);
        gpio_set_level(ISW_PIN_SCLK, 0);
    }
    gpio_set_level(ISW_PIN_DC, 1);
    gpio_set_direction(ISW_PIN_MOSI, GPIO_MODE_INPUT);
    gpio_pullup_en(ISW_PIN_MOSI);
    for (int i = 0; i < length * 8; i++) {
        esp_rom_delay_us(1);
        answer[i / 8] = (uint8_t)(answer[i / 8] << 1 | gpio_get_level(ISW_PIN_MOSI));
        gpio_set_level(ISW_PIN_SCLK, 1);
        esp_rom_delay_us(1);
        gpio_set_level(ISW_PIN_SCLK, 0);
    }
    gpio_set_level(ISW_PIN_CS, 1);
}

static void open_lines(void)
{
    // A firmware holds pins at their level for its sleep, and that outlives the wake. This may run right after one.
    gpio_deep_sleep_hold_dis();
    for (int pin = 0; pin < GPIO_NUM_MAX; pin++) {
        if ((OUTPUTS | INPUTS) >> pin & 1) gpio_hold_dis(pin);
    }
    gpio_config_t out = {.pin_bit_mask = OUTPUTS, .mode = GPIO_MODE_OUTPUT};
    gpio_config_t in = {.pin_bit_mask = INPUTS, .mode = GPIO_MODE_INPUT};
    gpio_config(&out);
    gpio_config(&in);
    gpio_set_level(ISW_PIN_CS, 1);
    gpio_set_level(ISW_PIN_SCLK, 0);
    gpio_set_level(ISW_PIN_RAIL, 1);
    wait_ms(50);
}

// Command 0x70 gives 0, a byte that is 0 on the readers the SDK saw and 0x0F in the emulator, and the id of the panel.
static const char *which(const uint8_t answer[5], freeink_panel_t *panel)
{
    static const uint8_t of_uc8179[] = {0x01, 0x40}, of_uc8279[] = {0x02, 0x03, 0x41, 0x42, 0x67, 0x68, 0x69};
    if (answer[0] == 0 && memchr(of_uc8179, answer[2], sizeof of_uc8179)) return *panel = FREEINK_UC8179, "UC8179";
    if (answer[0] == 0 && memchr(of_uc8279, answer[2], sizeof of_uc8279)) return *panel = FREEINK_UC8279, "UC8279";

    // An SSD1677 does not know the question and leaves the line alone, so five equal bytes are taken for it. That is a
    // conclusion and not an answer: the SDK knows a UC8279 of another reader that is silent too.
    for (int i = 1; i < 5; i++) {
        if (answer[i] != answer[0]) return NULL;
    }
    return answer[0] == 0x00 || answer[0] == 0xFF ? (*panel = FREEINK_SSD1677, "SSD1677") : NULL;
}

bool ask_panel(freeink_panel_t *panel, uint8_t *variant)
{
    open_lines();

    // One answer may be noise. Two that are equal are believed.
    const char *name = NULL;
    uint8_t answer[5] = {0}, again[5] = {0};
    for (int tries = 0; tries < 3 && !name; tries++) {
        reset();
        read_answer(0x70, answer, sizeof answer);
        reset();
        read_answer(0x70, again, sizeof again);
        if (memcmp(answer, again, sizeof answer) == 0) name = which(answer, panel);
    }
    printf("menu: panel %s, it says %02x %02x %02x %02x %02x\n", name ? name : "none that is known", answer[0], answer[1],
           answer[2], answer[3], answer[4]);
    reset(); // whatever the question did to a controller that does not know it
    *variant = answer[2];
    return name;
}
