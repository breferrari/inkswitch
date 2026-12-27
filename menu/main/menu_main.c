#include <stdio.h>

#include "esp_partition.h"
#include "isw_record.h"

static uint8_t sectors[2][ISW_SECTOR_BYTES];

void app_main(void)
{
    printf("inkswitch boot menu\n");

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
