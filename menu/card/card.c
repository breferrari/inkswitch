// The card's lines, its power and its file system. How the card is switched on is as in freeink-sdk, commit f588436f:
// libs/hardware/SDCardManager/src/SdmmcBlockDevice.cpp.
// MIT License, Copyright (c) 2026 FreeInk; the text is in LICENSES/freeink-sdk.txt.
#include "card.h"

#include "driver/gpio.h"
#include "driver/sdmmc_host.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "sdmmc_cmd.h"

#include "ff.h"
// After ff.h, which it needs.
#include "diskio.h"
#include ISW_BOARD_FILE

static sdmmc_card_t card;
static bool answers;
static FATFS volume;
static FIL file;

DSTATUS disk_initialize(BYTE drive)
{
    return disk_status(drive);
}

DSTATUS disk_status(BYTE drive)
{
    return drive == 0 && answers ? 0 : STA_NOINIT;
}

DRESULT disk_read(BYTE drive, BYTE *to, LBA_t sector, UINT count)
{
    if (disk_status(drive)) return RES_NOTRDY;
    return sdmmc_read_sectors(&card, to, sector, count) == ESP_OK ? RES_OK : RES_ERROR;
}

static void power(bool on)
{
    gpio_set_level(ISW_PIN_CARD_POWER, !on);
}

static void wait_ms(int ms)
{
    vTaskDelay(pdMS_TO_TICKS(ms) + 1);
}

// Off and on before each try, and a sector read before the card counts as there.
static bool find_card(void)
{
    static _Alignas(4) uint8_t sector[512];
    gpio_hold_dis(ISW_PIN_CARD_POWER); // a firmware may hold it over its sleep
    gpio_config_t line = {.pin_bit_mask = 1ULL << ISW_PIN_CARD_POWER, .mode = GPIO_MODE_OUTPUT};
    sdmmc_host_t host = SDMMC_HOST_DEFAULT();
    sdmmc_slot_config_t lines = SDMMC_SLOT_CONFIG_DEFAULT();
    host.max_freq_khz = SDMMC_FREQ_HIGHSPEED;
    lines.width = 1;
    lines.clk = ISW_PIN_CARD_CLK;
    lines.cmd = ISW_PIN_CARD_CMD;
    lines.d0 = ISW_PIN_CARD_D0;
    lines.flags |= SDMMC_SLOT_FLAG_INTERNAL_PULLUP;
    if (gpio_config(&line) != ESP_OK || sdmmc_host_init() != ESP_OK) return false;
    if (sdmmc_host_init_slot(host.slot, &lines) != ESP_OK) return false;
    for (int i = 0; i < 4; i++) {
        power(false);
        wait_ms(80);
        power(true);
        wait_ms(120);
        if (sdmmc_card_init(&host, &card) == ESP_OK && sdmmc_read_sectors(&card, sector, 0, 1) == ESP_OK) return true;
    }
    return false;
}

card_state_t card_open(const char *path, uint32_t *size)
{
    answers = find_card();
    if (!answers) return CARD_NONE;
    if (f_mount(&volume, "", 1) != FR_OK) return CARD_UNREADABLE;
    FRESULT got = f_open(&file, path, FA_READ);
    if (got != FR_OK) return got == FR_NO_FILE || got == FR_NO_PATH || got == FR_INVALID_NAME ? CARD_NO_FILE : CARD_UNREADABLE;
    *size = f_size(&file) > UINT32_MAX ? UINT32_MAX : (uint32_t)f_size(&file);
    return CARD_OPEN;
}

bool card_read(void *context, uint32_t offset, void *out, size_t length)
{
    (void)context;
    UINT got;
    if (f_tell(&file) != offset && (f_lseek(&file, offset) != FR_OK || f_tell(&file) != offset)) return false;
    return f_read(&file, out, length, &got) == FR_OK && got == length;
}

void card_close(void)
{
    f_unmount("");
    answers = false;
    sdmmc_host_deinit();
    power(false);
}
