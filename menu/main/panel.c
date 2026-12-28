// The three controllers of 800x480 panels. The commands, their order and their values are those of freeink-sdk, commit
// 4aee76c9: libs/display/FreeInkDisplay/src/driver (Uc8179Driver, Uc8279X4Driver, Ssd1677Driver) and
// libs/hardware/XteinkDetect. MIT License, Copyright (c) 2026 FreeInk; the text is in LICENSES/freeink-sdk.txt.
#include "panel.h"

#include <stdio.h>
#include <string.h>

#include "driver/gpio.h"
#include "driver/spi_master.h"
#include "esp_rom_sys.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include ISW_BOARD_FILE

// The UC controllers scan 600 gates, of which 480 are on the glass.
#define UC_HIDDEN_GATES 120

static enum { NO_PANEL, UC8179, UC8279, SSD1677 } panel;
static bool powered, drawn;
static spi_device_handle_t spi;
static DMA_ATTR uint8_t line[PANEL_ROW];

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

// Reads by hand, before the SPI driver has the pins: the panel answers on the line it is written on.
static void ask(uint8_t command, uint8_t *answer, int length)
{
    gpio_set_direction(ISW_PIN_MOSI, GPIO_MODE_OUTPUT);
    gpio_set_level(ISW_PIN_DC, 0);
    gpio_set_level(ISW_PIN_CS, 0);
    for (int bit = 7; bit >= 0; bit--) {
        gpio_set_level(ISW_PIN_MOSI, command >> bit & 1);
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

// Command 0x70 gives 0, a byte that is 0 on the readers the SDK saw and 0x0F in the emulator, and the id of the panel.
// An SSD1677 does not know it and leaves the line alone, so five equal bytes are taken for one. That is a conclusion and
// not an answer: the SDK knows a UC8279 of another reader that is silent too.
static int which(const uint8_t answer[5])
{
    static const uint8_t uc8179[] = {0x01, 0x40}, uc8279[] = {0x02, 0x03, 0x41, 0x42, 0x67, 0x68, 0x69};
    if (answer[0] == 0 && memchr(uc8179, answer[2], sizeof uc8179)) return UC8179;
    if (answer[0] == 0 && memchr(uc8279, answer[2], sizeof uc8279)) return UC8279;
    for (int i = 1; i < 5; i++) {
        if (answer[i] != answer[0]) return NO_PANEL;
    }
    return answer[0] == 0x00 || answer[0] == 0xFF ? SSD1677 : NO_PANEL;
}

// The panel listens while CS is low. By hand, as the firmwares do it: the emulator does not see it from the SPI driver.
static void listen(bool on)
{
    gpio_set_level(ISW_PIN_CS, on ? 0 : 1);
}

static void send(int is_data, size_t length)
{
    spi_transaction_t t = {.length = length * 8, .tx_buffer = line};
    gpio_set_level(ISW_PIN_DC, is_data);
    ESP_ERROR_CHECK(spi_device_polling_transmit(spi, &t));
}

static void command(uint8_t code, const void *data, size_t length)
{
    listen(true);
    line[0] = code;
    send(0, 1);
    if (length) {
        memcpy(line, data, length);
        send(1, length);
    }
    listen(false);
}

#define COMMAND(code, ...) command(code, (const uint8_t[]){__VA_ARGS__}, sizeof(const uint8_t[]){__VA_ARGS__})

static int busy_level(void)
{
    return panel == SSD1677 ? 1 : 0;
}

static void ready(void)
{
    int busy = busy_level();
    wait_ms(10); // the line may need a moment to say so
    for (int waited = 0; waited < 10000 && gpio_get_level(ISW_PIN_BUSY) == busy; waited += 10) wait_ms(10);
}

// Starts a refresh and waits for its end. The panel may take a while to say that it has begun, and what is sent before
// that would go into the running refresh.
static void refresh(uint8_t code)
{
    command(code, NULL, 0);
    for (int waited = 0; waited < 100 && gpio_get_level(ISW_PIN_BUSY) != busy_level(); waited++) esp_rom_delay_us(1000);
    ready();
}

static void send_rows(const uint8_t *frame, int from, int step, int count)
{
    for (int y = from; count--; y += step) {
        if (frame) memcpy(line, frame + y * PANEL_ROW, PANEL_ROW);
        else memset(line, 0xFF, PANEL_ROW);
        send(1, PANEL_ROW);
    }
}

// A plane without a frame is white. The two parts have the hidden gates at opposite ends, and count in opposite ways.
static void uc_plane(uint8_t code, const uint8_t *frame)
{
    command(code, NULL, 0);
    listen(true); // for the whole plane, as the SDK does
    if (panel == UC8279) send_rows(NULL, 0, 0, UC_HIDDEN_GATES);
    if (panel == UC8279) send_rows(frame, 0, 1, PANEL_HEIGHT);
    else send_rows(frame, PANEL_HEIGHT - 1, -1, PANEL_HEIGHT);
    if (panel == UC8179) send_rows(NULL, 0, 0, UC_HIDDEN_GATES);
    listen(false);
}

static void uc_begin(void)
{
    COMMAND(0x00, panel == UC8279 ? 0x37 : 0x3F, 0x48);
    COMMAND(0x61, 0x03, 0x20, 0x02, 0x58); // 800 x 600
    COMMAND(0x65, 0x00, 0x00, 0x00, 0x00);
    COMMAND(0x03, 0x00);
    COMMAND(0x30, panel == UC8279 ? 0x09 : 0x06);
    if (panel == UC8179) COMMAND(0x06, 0x25, 0x25, 0x3C, 0x25);
    COMMAND(0xE1, 0x02);
    if (panel == UC8179) COMMAND(0xE3, 0x22);
}

static void uc_show(const uint8_t *frame, bool whole)
{
    uc_plane(0x13, frame);
    if (whole) uc_plane(0x10, NULL);

    if (panel == UC8279) COMMAND(0x50, whole ? 0x97 : 0xD7);
    else COMMAND(0x50, 0x29, 0x07);
    COMMAND(0xE0, 0x02);
    COMMAND(0xE5, whole ? 0x1E : 0x5A);
    if (panel == UC8179) COMMAND(0x00, 0x1F, 0x48);
    if (!whole) {
        COMMAND(0x03, 0x00);
        COMMAND(0xE1, 0x02);
    }
    if (!powered) {
        command(0x04, NULL, 0);
        ready();
        COMMAND(0x82, 0x14);
        powered = true;
    }
    if (!whole) {
        command(0x91, NULL, 0);
        if (panel == UC8279) COMMAND(0x90, 0x00, 0x00, 0x03, 0x1F, 0x00, 0x78, 0x02, 0x57, 0x01);
    }
    if (panel == UC8279) COMMAND(0x00, 0x17, 0x48); // it takes this one only with the power on
    refresh(0x12);
    if (!whole) command(0x92, NULL, 0);
    if (panel == UC8179) COMMAND(0x50, 0xA9, 0x07);
    uc_plane(0x10, frame); // what the next frame is compared with
}

static void ssd_plane(uint8_t code, const uint8_t *frame)
{
    COMMAND(0x11, 0x01);
    COMMAND(0x44, 0x00, 0x00, 0x1F, 0x03);
    COMMAND(0x45, 0xDF, 0x01, 0x00, 0x00);
    COMMAND(0x4E, 0x00, 0x00);
    COMMAND(0x4F, 0xDF, 0x01);
    command(code, NULL, 0);
    listen(true);
    send_rows(frame, 0, 1, PANEL_HEIGHT);
    listen(false);
}

static void ssd_begin(void)
{
    command(0x12, NULL, 0);
    ready();
    COMMAND(0x18, 0x80);
    COMMAND(0x0C, 0xAE, 0xC7, 0xC3, 0xC0, 0x80);
    COMMAND(0x01, 0xDF, 0x01, 0x02);
    COMMAND(0x3C, 0x80);
}

static void ssd_show(const uint8_t *frame, bool whole)
{
    ssd_plane(0x24, frame);
    if (whole) ssd_plane(0x26, frame);
    COMMAND(0x21, whole ? 0x40 : 0x00);
    COMMAND(0x3C, 0xC0);
    if (whole) COMMAND(0x1A, 0x5A);
    COMMAND(0x22, whole ? 0xD7 : 0xFC);
    refresh(0x20);
    powered = !whole; // 0xD7 ends with the power off
    if (!whole) ssd_plane(0x26, frame);
}

bool panel_open(void)
{
    static const char *const names[] = {"none that is known", "UC8179", "UC8279", "SSD1677"};
    gpio_config_t out = {
        .pin_bit_mask = 1ULL << ISW_PIN_RAIL | 1ULL << ISW_PIN_DC | 1ULL << ISW_PIN_RESET | 1ULL << ISW_PIN_CS |
                        1ULL << ISW_PIN_SCLK,
        .mode = GPIO_MODE_OUTPUT,
    };
    gpio_config_t in = {.pin_bit_mask = 1ULL << ISW_PIN_BUSY | 1ULL << ISW_PIN_MOSI, .mode = GPIO_MODE_INPUT};
    gpio_config(&out);
    gpio_config(&in);
    gpio_set_level(ISW_PIN_CS, 1);
    gpio_set_level(ISW_PIN_SCLK, 0);
    gpio_set_level(ISW_PIN_RAIL, 1);
    wait_ms(50);

    // One answer may be noise. Two that are equal are believed.
    uint8_t answer[5] = {0}, again[5] = {0};
    for (int tries = 0; tries < 3 && !panel; tries++) {
        reset();
        ask(0x70, answer, sizeof answer);
        reset();
        ask(0x70, again, sizeof again);
        if (memcmp(answer, again, sizeof answer) == 0) panel = which(answer);
    }
    printf("menu: panel %s, it says %02x %02x %02x %02x %02x\n", names[panel], answer[0], answer[1], answer[2],
           answer[3], answer[4]);
    reset(); // whatever the question did to a controller that does not know it
    if (!panel) return false;

    spi_bus_config_t bus = {
        .sclk_io_num = ISW_PIN_SCLK, .mosi_io_num = ISW_PIN_MOSI, .miso_io_num = -1,
        .quadwp_io_num = -1, .quadhd_io_num = -1,
    };
    spi_device_interface_config_t device = {.clock_speed_hz = 16 * 1000 * 1000, .spics_io_num = -1, .queue_size = 1};
    if (spi_bus_initialize(SPI2_HOST, &bus, SPI_DMA_CH_AUTO) != ESP_OK ||
        spi_bus_add_device(SPI2_HOST, &device, &spi) != ESP_OK) {
        panel = NO_PANEL;
        return false;
    }
    if (panel == SSD1677) ssd_begin();
    else uc_begin();
    return true;
}

void panel_show(const uint8_t frame[PANEL_HEIGHT * PANEL_ROW])
{
    if (!panel) return;
    if (panel == SSD1677) ssd_show(frame, !drawn);
    else uc_show(frame, !drawn);
    drawn = true;
}

void panel_close(void)
{
    if (!panel) return;
    if (panel == SSD1677) {
        if (powered) {
            COMMAND(0x3C, 0x80);
            COMMAND(0x22, 0x03);
            command(0x20, NULL, 0);
            wait_ms(200);
            ready();
        }
        COMMAND(0x10, 0x03);
    } else {
        if (powered) {
            command(0x02, NULL, 0);
            ready();
        }
        COMMAND(0x07, 0xA5);
    }
    panel = NO_PANEL;
}
