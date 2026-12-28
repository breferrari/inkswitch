#include <stdio.h>

#include "esp_ota_ops.h"
#include "esp_partition.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "isw_record.h"

// A reader that nobody looks at goes on by itself.
#define WAIT_MS (30 * 1000)

static uint8_t sectors[2][ISW_SECTOR_BYTES];

static void say_what_the_record_holds(void)
{
    const esp_partition_t *kept = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ISW_RECORD_SUBTYPE, NULL);
    if (!kept || esp_partition_read(kept, 0, sectors, sizeof sectors) != ESP_OK) {
        printf("menu record: cannot be read\n");
        return;
    }
    isw_answer_t answer = isw_record_choose(sectors[0], sectors[1], ISW_SECTOR_BYTES);
    printf("menu record: found %d", (int)answer.found);
    if (answer.current >= 0) printf(", sector %d, chosen %d", answer.current, answer.record.chosen);
    printf("\n");
}

void app_main(void)
{
    printf("inkswitch boot menu\n");
    say_what_the_record_holds();

    // The slot of otadata. After a restart that software asked for, the loader starts it without the menu.
    const esp_partition_t *slot = esp_ota_get_boot_partition();
    esp_app_desc_t app;
    if (!slot || slot->subtype == ESP_PARTITION_SUBTYPE_APP_FACTORY ||
        esp_ota_get_partition_description(slot, &app) != ESP_OK) {
        printf("menu: nothing to start\n");
        return;
    }
    // So if the menu runs after anything but a reset by hand, that slot did not start, and would not the next time.
    // These two are what ESP-IDF v5.5.5 makes of the three reasons that the loader takes for a reset by hand.
    esp_reset_reason_t reason = esp_reset_reason();
    if (reason != ESP_RST_POWERON && reason != ESP_RST_USB) {
        printf("menu: %s does not start\n", slot->label);
        return;
    }
    vTaskDelay(pdMS_TO_TICKS(WAIT_MS));
    printf("menu: start %s\n", slot->label);
    fflush(stdout);
    esp_restart();
}
