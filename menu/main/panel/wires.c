// The lines of an 800x480 panel. The commands, their order and their values are those of freeink-sdk, commit 4aee76c9:
// libs/hardware/XteinkDetect and libs/display/FreeInkDisplay/src/EpdBus.
// MIT License, Copyright (c) 2026 FreeInk; the text is in LICENSES/freeink-sdk.txt.
#include "wires.h"

#include <string.h>

#include "driver/gpio.h"
#include "driver/spi_master.h"
#include "esp_rom_sys.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "panel.h"
#include ISW_BOARD_FILE

#define OUTPUTS (1ULL << ISW_PIN_RAIL | 1ULL << ISW_PIN_DC | 1ULL << ISW_PIN_RESET | 1ULL << ISW_PIN_CS | \
                 1ULL << ISW_PIN_SCLK)
#define INPUTS (1ULL << ISW_PIN_BUSY | 1ULL << ISW_PIN_MOSI)

static int busy_level;
static spi_device_handle_t spi;
static DMA_ATTR uint8_t line[PANEL_ROW];

void wires_wait_ms(int ms)
{
    vTaskDelay(pdMS_TO_TICKS(ms) + 1);
}

void wires_reset(void)
{
    gpio_set_level(ISW_PIN_RESET, 1);
    wires_wait_ms(10);
    gpio_set_level(ISW_PIN_RESET, 0);
    wires_wait_ms(50);
    gpio_set_level(ISW_PIN_RESET, 1);
    wires_wait_ms(50);
}

// Reads by hand, before the SPI driver has the pins: the panel answers on the line it is written on.
void wires_ask(uint8_t code, uint8_t *answer, int length)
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

// The panel listens while CS is low. By hand, as the firmwares do it: the emulator does not see it from the SPI driver.
void wires_listen(bool on)
{
    gpio_set_level(ISW_PIN_CS, on ? 0 : 1);
}

static void send(int is_data, size_t length)
{
    spi_transaction_t t = {.length = length * 8, .tx_buffer = line};
    gpio_set_level(ISW_PIN_DC, is_data);
    ESP_ERROR_CHECK(spi_device_polling_transmit(spi, &t));
}

void wires_command(uint8_t code, const void *data, size_t length)
{
    wires_listen(true);
    line[0] = code;
    send(0, 1);
    if (length) {
        memcpy(line, data, length);
        send(1, length);
    }
    wires_listen(false);
}

void wires_ready(void)
{
    wires_wait_ms(10); // the line may need a moment to say so
    for (int waited = 0; waited < 10000 && gpio_get_level(ISW_PIN_BUSY) == busy_level; waited += 10) wires_wait_ms(10);
}

// Starts a refresh and waits for its end. The panel may take a while to say that it has begun, and what is sent before
// that would go into the running refresh.
void wires_refresh(uint8_t code)
{
    wires_command(code, NULL, 0);
    for (int waited = 0; waited < 100 && gpio_get_level(ISW_PIN_BUSY) != busy_level; waited++) esp_rom_delay_us(1000);
    wires_ready();
}

void wires_rows(const uint8_t *frame, int from, int step, int count)
{
    for (int y = from; count--; y += step) {
        if (frame) memcpy(line, frame + y * PANEL_ROW, PANEL_ROW);
        else memset(line, 0xFF, PANEL_ROW);
        send(1, PANEL_ROW);
    }
}

void wires_open(void)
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
    wires_wait_ms(50);
}

bool wires_start(int level)
{
    spi_bus_config_t bus = {
        .sclk_io_num = ISW_PIN_SCLK, .mosi_io_num = ISW_PIN_MOSI, .miso_io_num = -1,
        .quadwp_io_num = -1, .quadhd_io_num = -1,
    };
    spi_device_interface_config_t device = {.clock_speed_hz = 16 * 1000 * 1000, .spics_io_num = -1, .queue_size = 1};
    busy_level = level;
    return spi_bus_initialize(SPI2_HOST, &bus, SPI_DMA_CH_AUTO) == ESP_OK &&
           spi_bus_add_device(SPI2_HOST, &device, &spi) == ESP_OK;
}
