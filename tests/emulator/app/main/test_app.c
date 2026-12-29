// Says who it is and why it started, and then does what the test ordered for this start: "restart", "sleep", "crash",
// "keep" for a value in the register that the loader counts in, and a restart, "late" for a crash after a minute,
// "confirm" for a restart after it said that it works, "back" for the firmware from before, by its own call, "update" for
// an update with a copy of itself, and a restart, "try" for one that is on trial, "damage" for a sleep after a change inside
// its own image, "forget" for the same with an empty register,
// "over" to hand over to the other slot, "hand" for the same with an otadata of its own making, "unsure" for "over" as a
// firmware does it that is built with ESP-IDF's rollback, "menu" to name the factory partition, or "done". The orders are words in the
// partition coredump, one for each start.
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "esp_app_desc.h"
#include "esp_attr.h"
#include "esp_flash_partitions.h"
#include "esp_ota_ops.h"
#include "esp_partition.h"
#include "esp_rom_crc.h"
#include "esp_sleep.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "soc/rtc_cntl_reg.h"
#include "soc/soc.h"
#include "spi_flash_mmap.h"

#define KEPT 0x15377E57u
#define OWN_VALUE 0x12345678u

// Kept over a software reset and a deep sleep, and anything after a power-on.
static RTC_NOINIT_ATTR uint32_t mark, starts;

static void find_order(char *order, size_t size)
{
    char orders[128] = {0};
    const esp_partition_t *place = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_COREDUMP, NULL);
    if (!place || esp_partition_read(place, 0, orders, sizeof orders - 1) != ESP_OK) return;
    char *rest = orders, *word = NULL;
    for (uint32_t i = 0; i < starts; i++) word = strtok_r(i ? NULL : orders, " ", &rest);
    if (word) strlcpy(order, word, size);
}

// This app is built without the way back, so ESP-IDF leaves the state of its new entry empty. It is the later one.
static void put_on_trial(void)
{
    const esp_partition_t *otadata = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_OTA, NULL);
    esp_ota_select_entry_t entries[2];
    for (int i = 0; i < 2; i++) ESP_ERROR_CHECK(esp_partition_read(otadata, i * 4096, &entries[i], sizeof entries[i]));
    bool first = entries[0].ota_seq != UINT32_MAX && (entries[1].ota_seq == UINT32_MAX || entries[0].ota_seq > entries[1].ota_seq);
    const uint32_t state = ESP_OTA_IMG_NEW;
    size_t at = (first ? 0 : 4096) + offsetof(esp_ota_select_entry_t, ota_state);
    ESP_ERROR_CHECK(esp_partition_write(otadata, at, &state, sizeof state));
}

// As a firmware does it: into the next OTA slot, and then it lets otadata name that one.
static void update(bool on_trial)
{
    static char piece[4096];
    const esp_partition_t *from = esp_ota_get_running_partition(), *to = esp_ota_get_next_update_partition(NULL);
    const size_t size = 256 * 1024; // longer than this app
    esp_ota_handle_t handle;
    ESP_ERROR_CHECK(esp_ota_begin(to, size, &handle));
    for (size_t at = 0; at < size; at += sizeof piece) {
        ESP_ERROR_CHECK(esp_partition_read(from, at, piece, sizeof piece));
        ESP_ERROR_CHECK(esp_ota_write(handle, piece, sizeof piece));
    }
    ESP_ERROR_CHECK(esp_ota_end(handle));
    ESP_ERROR_CHECK(esp_ota_set_boot_partition(to));
    if (on_trial) put_on_trial();
    printf("test app: updated\n");
    fflush(stdout);
    esp_restart();
}

// In the image and mapped as the rest of it, and nothing reads it. An erased byte can be written.
static const uint8_t spare[64] __attribute__((used, aligned(4))) = {[0 ... 63] = 0xFF};

// Changes bytes inside a segment, so neither the checksum nor the hash of the image fits any more.
static void damage(void)
{
    const esp_partition_t *own = esp_ota_get_running_partition();
    const uint8_t none[sizeof spare] = {0};
    ESP_ERROR_CHECK(esp_partition_write(own, spi_flash_cache2phys(spare) - own->address, none, sizeof none));
}

static const esp_partition_t *other_slot(void)
{
    return esp_ota_get_next_update_partition(NULL);
}

// Without ESP-IDF's function, which looks at the image first and picks the entry and its number. At least one of the
// two entries has to be there.
static void write_otadata(void)
{
    const esp_partition_t *otadata = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_OTA, NULL);
    esp_ota_select_entry_t entries[2], next = {.ota_state = ESP_OTA_IMG_UNDEFINED};
    for (int i = 0; i < 2; i++) ESP_ERROR_CHECK(esp_partition_read(otadata, i * 4096, &entries[i], sizeof entries[i]));
    uint32_t first = entries[0].ota_seq, second = entries[1].ota_seq;
    bool into_first = first == UINT32_MAX || (second != UINT32_MAX && second > first);
    uint32_t last = into_first ? second : first;
    memset(next.seq_label, 0xFF, sizeof next.seq_label);
    next.ota_seq = last + 1; // of two slots, the other one's
    next.crc = esp_rom_crc32_le(UINT32_MAX, (const uint8_t *)&next.ota_seq, sizeof next.ota_seq);
    size_t at = into_first ? 0 : 4096;
    ESP_ERROR_CHECK(esp_partition_erase_range(otadata, at, 4096));
    ESP_ERROR_CHECK(esp_partition_write(otadata, at, &next, sizeof next));
}

static void hand_over(const char *how)
{
    if (!strcmp(how, "hand")) {
        write_otadata();
    } else if (!strcmp(how, "menu")) {
        ESP_ERROR_CHECK(esp_ota_set_boot_partition(
            esp_partition_find_first(ESP_PARTITION_TYPE_APP, ESP_PARTITION_SUBTYPE_APP_FACTORY, NULL)));
    } else {
        ESP_ERROR_CHECK(esp_ota_set_boot_partition(other_slot()));
        if (!strcmp(how, "unsure")) put_on_trial();
    }
    esp_restart();
}

void app_main(void)
{
    esp_reset_reason_t reason = esp_reset_reason();
    // The menu app may run first, so the first start need not be a power-on.
    starts = mark == KEPT ? starts + 1 : 1;
    mark = KEPT;

    printf("test app: name=%s partition=%s start=%u reason=%d wake=%d\n", esp_app_get_description()->project_name,
           esp_ota_get_running_partition()->label, (unsigned)starts, (int)reason, (int)esp_sleep_get_wakeup_cause());
    if (REG_READ(RTC_CNTL_STORE0_REG) == OWN_VALUE) printf("test app: its own value is still in the register\n");
    fflush(stdout);

    char order[16] = "done";
    find_order(order, sizeof order);
    if (!strcmp(order, "late")) vTaskDelay(pdMS_TO_TICKS(61 * 1000));
    if (!strcmp(order, "update") || !strcmp(order, "try")) update(!strcmp(order, "try"));
    if (!strcmp(order, "over") || !strcmp(order, "hand") || !strcmp(order, "unsure") || !strcmp(order, "menu")) hand_over(order);
    if (!strcmp(order, "confirm")) esp_ota_mark_app_valid_cancel_rollback();
    if (!strcmp(order, "back")) esp_ota_mark_app_invalid_rollback_and_reboot();
    if (!strcmp(order, "crash") || !strcmp(order, "late")) abort();
    if (!strcmp(order, "keep")) {
        REG_WRITE(RTC_CNTL_STORE0_REG, OWN_VALUE);
        esp_restart();
    }
    if (!strcmp(order, "restart") || !strcmp(order, "confirm")) esp_restart();
    if (!strcmp(order, "damage") || !strcmp(order, "forget")) damage();
    if (!strcmp(order, "forget")) REG_WRITE(RTC_CNTL_STORE0_REG, 0);
    if (!strcmp(order, "sleep") || !strcmp(order, "damage") || !strcmp(order, "forget")) esp_deep_sleep(200 * 1000);
    printf("test app: done\n");
}
