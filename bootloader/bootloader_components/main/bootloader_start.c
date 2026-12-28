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
#include "esp32s3/rom/rtc.h"
#include "isw_crash.h"
#include "isw_record.h"
#include "isw_start.h"
#include "isw_table.h"
#include "soc/reset_reasons.h"
#include "soc/rtc.h"
#include "soc/rtc_cntl_reg.h"
#include "soc/soc.h"

static const char* TAG = "boot";

static int select_partition_number(bootloader_state_t *bs, isw_start_t start);
static isw_start_t why_it_started(void);
static int slot_named(const bootloader_state_t *bs);
static bool keeps_crashing(int slot);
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

    isw_start_t start = why_it_started();
    say_what_the_record_holds();

    // 2. Select the number of boot partition
    bootloader_state_t bs = {0};
    int boot_index = select_partition_number(&bs, start);
    if (boot_index == INVALID_INDEX) {
        bootloader_reset();
    }

    // 3. Load the app image for booting
    bootloader_utility_load_boot_image(&bs, boot_index);
}

// The chip keeps the reason of its last reset. The Reset button cannot be told from a power-on, and the installer resets
// the chip over USB. Everything else is a wake, or the running software's own doing, a crash and a watchdog included.
static isw_start_t why_it_started(void)
{
    soc_reset_reason_t reason = esp_rom_get_reset_reason(0);
    bool by_hand = reason == RESET_REASON_CHIP_POWER_ON || reason == RESET_REASON_CORE_USB_UART ||
                   reason == RESET_REASON_CORE_USB_JTAG;
    // The installer knows this loader by the text "inkswitch loader: " in it.
    esp_rom_printf("[%s] inkswitch loader: reset reason %d, %s\n", TAG, (int)reason,
                   reason == RESET_REASON_CORE_DEEP_SLEEP ? "wake" : by_hand ? "by hand" : "restart");
    return by_hand ? ISW_BY_HAND : ISW_GO_ON;
}

// The record's partition has a type of our own, so it is found by that and not by its name.
static bool find_record(uint32_t *offset)
{
    static isw_table_t table; // too much for the stack
    // The size is what the flash chip says of itself: an image header may name a smaller one.
    uint32_t size_bits = bootloader_read_flash_id() & 0xFF;
    if (size_bits < 20 || size_bits > 27) return false;
    const uint8_t *bytes = bootloader_mmap(ESP_PARTITION_TABLE_OFFSET, ISW_TABLE_BYTES);
    if (!bytes) return false;
    isw_table_state_t state = isw_table_read(bytes, ISW_TABLE_BYTES, 1u << size_bits, &table);
    // Before anything else is read: the bootloader can map one part of the flash at a time.
    bootloader_munmap(bytes);
    if (state != ISW_TABLE_OK) {
        esp_rom_printf("[%s] inkswitch table: odd, %d\n", TAG, (int)state);
        return false;
    }

    const isw_partition_t *record = isw_table_find(&table, PART_TYPE_DATA, ISW_RECORD_SUBTYPE);
    if (!record || record->size < 2 * ISW_SECTOR_BYTES) return false;
    *offset = record->offset;
    return true;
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
    esp_rom_printf("[%s] inkswitch record: found %d", TAG, (int)answer.found);
    if (answer.current >= 0) esp_rom_printf(", sector %d, chosen %d", answer.current, answer.record.chosen);
    esp_rom_printf("\n");
}

// Which partition to start. ESP-IDF still reads otadata, and still checks an image before it starts it.
static int select_partition_number(bootloader_state_t *bs, isw_start_t start)
{
    if (!bootloader_utility_load_partition_table(bs)) {
        ESP_LOGE(TAG, "load partition table error!");
        return INVALID_INDEX;
    }
    // Without a menu app this is a plain loader, as while inkswitch is removed: otadata's slot, or the first that starts.
    bool plain = !bs->factory.offset || !bs->factory.size || bs->app_count != 2;
    if (plain) return bootloader_utility_get_selected_boot_partition(bs);

    // ESP-IDF's function notes in otadata that a new image was started, or that it had its try and was not confirmed. When
    // the menu app starts first, neither is true.
    int named = start == ISW_BY_HAND ? slot_named(bs) : bootloader_utility_get_selected_boot_partition(bs);
    if (start == ISW_GO_ON && (named == 0 || named == 1) && keeps_crashing(named)) start = ISW_GIVE_UP;

    // ESP-IDF tries the slots downwards from the one it is given, and starts the next one without a word. So the three
    // places are put into its list in our order, last one first. The app finds its own partition by its address.
    isw_try_t order[ISW_TRIES];
    isw_start_order(start, named, order);
    const esp_partition_pos_t places[ISW_TRIES] = {bs->ota[0], bs->ota[1], bs->factory};
    for (int i = 0; i < ISW_TRIES; i++) bs->ota[ISW_TRIES - 1 - i] = places[order[i]];
    bs->app_count = ISW_TRIES;
    bs->factory.size = 0;
    return ISW_TRIES - 1;
}

// The slot that otadata names, read without a write.
static int slot_named(const bootloader_state_t *bs)
{
    esp_ota_select_entry_t entries[2];
    if (!bs->ota_info.offset || bootloader_common_read_otadata(&bs->ota_info, entries) != ESP_OK) return INVALID_INDEX;
    int active = bootloader_common_get_active_otadata(entries);
    return active < 0 ? INVALID_INDEX : (int)((entries[active].ota_seq - 1) % bs->app_count);
}

// The count is in a register that ESP-IDF v5.5.5 calls reserved and does not use. Every reset keeps it but a power-on and
// that of the RTC watchdog, which guards a firmware until it has come up.
static bool keeps_crashing(int slot)
{
    uint32_t now = (uint32_t)(rtc_time_get() / SOC_CLK_RC_SLOW_FREQ_APPROX);
    bool crashed = isw_crash_was_one((int)esp_rom_get_reset_reason(0), REG_READ(RTC_RESET_CAUSE_REG));
    uint32_t word = isw_crash_count(REG_READ(RTC_CNTL_STORE0_REG), crashed, slot, now);
    REG_WRITE(RTC_CNTL_STORE0_REG, word);
    return isw_crash_too_many(word);
}

#if CONFIG_LIBC_NEWLIB
// Return global reent struct if any newlib functions are linked to bootloader
struct _reent *__getreent(void)
{
    return _GLOBAL_REENT;
}
#endif
