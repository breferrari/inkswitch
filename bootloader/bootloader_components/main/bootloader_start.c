/*
 * SPDX-FileCopyrightText: 2015-2021 Espressif Systems (Shanghai) CO LTD
 *
 * SPDX-License-Identifier: Apache-2.0
 */
/*
 * From ESP-IDF v5.5.5, examples/custom_bootloader/bootloader_override. Changed for inkswitch.
 */
#include <stdbool.h>
#include <sys/reent.h>
#include "sdkconfig.h"
#include "esp_log.h"
#include "bootloader_init.h"
#include "bootloader_utility.h"
#include "bootloader_common.h"
#include "bootloader_flash_priv.h"
#include "esp_flash_partitions.h"
#include "esp_rom_sys.h"
#include "isw_record.h"
#include "soc/reset_reasons.h"

static const char* TAG = "boot";

static int select_partition_number(bootloader_state_t *bs);
static void say_why_it_started(void);
static void say_what_the_record_holds(void);

/*
 * We arrive here after the ROM bootloader finished loading this second stage bootloader from flash.
 * The hardware is mostly uninitialized, flash cache is down and the app CPU is in reset.
 * We do have a stack, so we can do the initialization in C.
 */
void __attribute__((noreturn)) call_start_cpu0(void)
{
    // 1. Hardware initialization
    if (bootloader_init() != ESP_OK) {
        bootloader_reset();
    }

    say_why_it_started();
    say_what_the_record_holds();

#ifdef CONFIG_BOOTLOADER_SKIP_VALIDATE_IN_DEEP_SLEEP
    // If this boot is a wake up from the deep sleep then go to the short way,
    // try to load the application which worked before deep sleep.
    // It skips a lot of checks due to it was done before (while first boot).
    bootloader_utility_load_boot_image_from_deep_sleep();
    // If it is not successful try to load an application as usual.
#endif

    // 2. Select the number of boot partition
    bootloader_state_t bs = {0};
    int boot_index = select_partition_number(&bs);
    if (boot_index == INVALID_INDEX) {
        bootloader_reset();
    }

    // 3. Load the app image for booting
    bootloader_utility_load_boot_image(&bs, boot_index);
}

// The chip keeps the reason of its last reset. A wake from deep sleep is one of them.
static void say_why_it_started(void)
{
    soc_reset_reason_t reason = esp_rom_get_reset_reason(0);
    esp_rom_printf("[%s] inkswitch loader: reset reason %d, %s\n", TAG, (int)reason,
                   reason == RESET_REASON_CORE_DEEP_SLEEP ? "wake" : "no wake");
}

// The record's partition has a type of our own, so it is found by that and not by its name.
static bool find_record(uint32_t *offset)
{
    const esp_partition_info_t *table = bootloader_mmap(ESP_PARTITION_TABLE_OFFSET, ESP_PARTITION_TABLE_MAX_LEN);
    if (!table) return false;
    bool found = false;
    for (int i = 0; i < ESP_PARTITION_TABLE_MAX_ENTRIES && table[i].magic == ESP_PARTITION_MAGIC; i++) {
        if (table[i].type == PART_TYPE_DATA && table[i].subtype == ISW_RECORD_SUBTYPE &&
            table[i].pos.size >= 2 * ISW_SECTOR_BYTES) {
            *offset = table[i].pos.offset;
            found = true;
            break;
        }
    }
    bootloader_munmap(table);
    return found;
}

// Only reads. What to do with the answer is not decided here yet.
static void say_what_the_record_holds(void)
{
    // A later version may be longer than ours, so whole sectors are read. Too much for the stack.
    static uint8_t sectors[2][ISW_SECTOR_BYTES] __attribute__((aligned(4)));
    uint32_t offset;
    if (!find_record(&offset) ||
        bootloader_flash_read(offset, sectors, sizeof sectors, true) != ESP_OK) {
        esp_rom_printf("[%s] inkswitch record: cannot be read\n", TAG);
        return;
    }
    isw_answer_t answer = isw_record_choose(sectors[0], sectors[1], ISW_SECTOR_BYTES);
    esp_rom_printf("[%s] inkswitch record: found %d, sector %d, chosen %d\n", TAG, (int)answer.found, answer.current,
                   answer.record.chosen);
}

// Select the number of boot partition
static int select_partition_number(bootloader_state_t *bs)
{
    // 1. Load partition table
    if (!bootloader_utility_load_partition_table(bs)) {
        ESP_LOGE(TAG, "load partition table error!");
        return INVALID_INDEX;
    }

    // 2. Select the number of boot partition
    return bootloader_utility_get_selected_boot_partition(bs);
}

#if CONFIG_LIBC_NEWLIB
// Return global reent struct if any newlib functions are linked to bootloader
struct _reent *__getreent(void)
{
    return _GLOBAL_REENT;
}
#endif
