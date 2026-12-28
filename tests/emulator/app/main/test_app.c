// Says who it is and why it started, then goes through a restart and a sleep, so that a log shows all three starts.
#include <stdint.h>
#include <stdio.h>

#include "esp_app_desc.h"
#include "esp_attr.h"
#include "esp_ota_ops.h"
#include "esp_sleep.h"
#include "esp_system.h"

#define KEPT 0x15377E57u

// Kept over a software reset and a deep sleep, and anything after a power-on.
static RTC_NOINIT_ATTR uint32_t mark, starts;

void app_main(void)
{
    esp_reset_reason_t reason = esp_reset_reason();
    // The menu app may run first, so the first start need not be a power-on.
    starts = mark == KEPT ? starts + 1 : 1;
    mark = KEPT;

    printf("test app: name=%s partition=%s start=%u reason=%d wake=%d\n", esp_app_get_description()->project_name,
           esp_ota_get_running_partition()->label, (unsigned)starts, (int)reason, (int)esp_sleep_get_wakeup_cause());
    fflush(stdout);

    if (starts == 1) {
        esp_restart();
    } else if (starts == 2) {
        esp_deep_sleep(200 * 1000);
    }
    printf("test app: done\n");
}
