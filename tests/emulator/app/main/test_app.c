// Says who it is and why it started, and then does what the test ordered for this start: "restart", "sleep", "crash",
// "keep" for a value in the register that the loader counts in, and a restart, "late" for a crash after a minute, "confirm"
// for a restart after it said that it works, "update" for an update with a copy of itself, and a restart, or "done". The
// orders are words in the partition coredump, one for each start.
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "esp_app_desc.h"
#include "esp_attr.h"
#include "esp_ota_ops.h"
#include "esp_partition.h"
#include "esp_sleep.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "soc/rtc_cntl_reg.h"
#include "soc/soc.h"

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

// As a firmware does it: into the next OTA slot, and then it lets otadata name that one.
static void update(void)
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
    printf("test app: updated\n");
    fflush(stdout);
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
    if (!strcmp(order, "update")) update();
    if (!strcmp(order, "confirm")) esp_ota_mark_app_valid_cancel_rollback();
    if (!strcmp(order, "crash") || !strcmp(order, "late")) abort();
    if (!strcmp(order, "keep")) {
        REG_WRITE(RTC_CNTL_STORE0_REG, OWN_VALUE);
        esp_restart();
    }
    if (!strcmp(order, "restart") || !strcmp(order, "confirm")) esp_restart();
    if (!strcmp(order, "sleep")) esp_deep_sleep(200 * 1000);
    printf("test app: done\n");
}
