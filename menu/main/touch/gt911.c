// The GT911. Its registers, its start and its two addresses were read in freeink-sdk (commit 96fae03, MIT, its notice is in
// sdk/LICENSE), libs/hardware/InputManager. That code needs Arduino's Wire, so this is written anew for ESP-IDF.
//
// The chip keeps its settings through a restart, and the firmwares use them. So the only thing ever written to it is the zero
// that says a report was read.
#include "chip.h"

#include <stddef.h>
#include <stdint.h>

#include "driver/gpio.h"
#include "driver/i2c_master.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include ISW_BOARD_FILE

#define ANSWER_MS 10
#define STATUS 0x814E // bit 7: a report is there. Bits 0 to 3: how many fingers
#define POINTS 0x8150

static const uint8_t addresses[] = {0x5D, 0x14};
static const gpio_num_t pins[] = {ISW_PIN_TOUCH_SDA, ISW_PIN_TOUCH_SCL, ISW_PIN_TOUCH_INT, ISW_PIN_TOUCH_RESET, ISW_PIN_TOUCH_POWER};
static i2c_master_bus_handle_t bus;
static i2c_master_dev_handle_t chip;

static void drive(gpio_num_t pin, int level)
{
    gpio_set_level(pin, level);
    gpio_set_direction(pin, GPIO_MODE_OUTPUT);
}

static void wait(int ms)
{
    vTaskDelay(pdMS_TO_TICKS(ms));
}

// The level of the interrupt pin at the end of a reset gives the address: low is the first one. The times are the SDK's.
static void reset(int level)
{
    drive(ISW_PIN_TOUCH_RESET, 0);
    drive(ISW_PIN_TOUCH_INT, level);
    wait(10);
    gpio_set_level(ISW_PIN_TOUCH_RESET, 1);
    wait(60);
    gpio_set_direction(ISW_PIN_TOUCH_INT, GPIO_MODE_INPUT);
    wait(50);
}

static bool answers(void)
{
    for (size_t i = 0; i < sizeof addresses; i++) {
        if (i2c_master_probe(bus, addresses[i], ANSWER_MS) != ESP_OK) continue;
        i2c_device_config_t device = {.device_address = addresses[i], .scl_speed_hz = 400 * 1000};
        return i2c_master_bus_add_device(bus, &device, &chip) == ESP_OK;
    }
    return false;
}

bool chip_open(void)
{
    // A firmware holds pins at their level for its sleep, and that outlives the wake.
    for (size_t i = 0; i < sizeof pins / sizeof *pins; i++) gpio_hold_dis(pins[i]);
    drive(ISW_PIN_TOUCH_POWER, 0);
    wait(50);
    i2c_master_bus_config_t config = {
        .i2c_port = I2C_NUM_0, .sda_io_num = ISW_PIN_TOUCH_SDA, .scl_io_num = ISW_PIN_TOUCH_SCL,
        .clk_source = I2C_CLK_SRC_DEFAULT, .glitch_ignore_cnt = 7, .flags.enable_internal_pullup = true,
    };
    if (i2c_new_master_bus(&config, &bus) != ESP_OK) {
        bus = NULL;
    } else {
        // One that answers is left as it is, at the address that it has.
        if (answers()) return true;
        for (int level = 0; level < 2; level++) {
            reset(level);
            if (answers()) return true;
        }
    }
    chip_close(false);
    return false;
}

static bool read(uint16_t at, uint8_t *bytes, size_t count)
{
    uint8_t place[2] = {at >> 8, at & 0xFF};
    return i2c_master_transmit_receive(chip, place, sizeof place, bytes, count, ANSWER_MS) == ESP_OK;
}

static bool was_read(void)
{
    static const uint8_t zero[] = {STATUS >> 8, STATUS & 0xFF, 0};
    return i2c_master_transmit(chip, zero, sizeof zero, ANSWER_MS) == ESP_OK;
}

bool chip_look(isw_finger_t *finger, int *x, int *y)
{
    uint8_t status, at[4];
    *finger = ISW_FINGER_SAME;
    if (!read(STATUS, &status, 1)) return false;
    if (!(status & 0x80)) return true;
    bool down = status & 0x0F;
    if (down && !read(POINTS, at, sizeof at)) return false;
    if (!was_read()) return false;
    *finger = down ? ISW_FINGER_DOWN : ISW_FINGER_UP;
    if (down) {
        *x = at[0] | at[1] << 8;
        *y = at[2] | at[3] << 8;
    }
    return true;
}

void chip_close(bool asleep)
{
    // Each transfer above ends before its call returns, so none is under way here.
    if (chip) i2c_master_bus_rm_device(chip);
    if (bus) i2c_del_master_bus(bus);
    chip = NULL;
    bus = NULL;
    for (size_t i = 0; i < sizeof pins / sizeof *pins; i++) {
        gpio_hold_dis(pins[i]);
        gpio_reset_pin(pins[i]);
    }
    if (!asleep) return;
    // Left alone the pin floats in the deep sleep, and the chip may run on from the battery. The SDK does the same.
    drive(ISW_PIN_TOUCH_POWER, 1);
    gpio_hold_en(ISW_PIN_TOUCH_POWER);
}
