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
#include "esp_image_format.h"
#include "esp_log.h"
#include "bootloader_init.h"
#include "bootloader_utility.h"
#include "bootloader_common.h"
#include "esp_rom_sys.h"
#include "esp32s3/rom/rtc.h"
#include "isw_crash.h"
#include "isw_start.h"
#include "soc/reset_reasons.h"
#include "soc/rtc.h"
#include "soc/rtc_cntl_reg.h"
#include "soc/soc.h"

static const char* TAG = "boot";

static int select_partition_number(bootloader_state_t *bs, isw_start_t start);
static isw_start_t why_it_started(void);
static int slot_named(const bootloader_state_t *bs, bool *on_trial);
static bool keeps_crashing(int slot);

// The slot that otadata names, if this start goes on with it and it is no update on trial: where it is, and whether its
// image need not be read whole.
static struct {
    uint32_t offset;
    bool quick;
} going_on;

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

    // Whoever resets a reader by hand may have written to it, so what was checked before counts no more.
    uint32_t kept = REG_READ(RTC_CNTL_STORE0_REG);
    if (start == ISW_BY_HAND && isw_checked_no(kept) != kept) REG_WRITE(RTC_CNTL_STORE0_REG, isw_checked_no(kept));

    // ESP-IDF's function notes in otadata that a new image was started, or that it had its try and was not confirmed. When
    // the menu app starts first, neither is true.
    bool on_trial = false;
    int named = start == ISW_BY_HAND ? slot_named(bs, &on_trial) : bootloader_utility_get_selected_boot_partition(bs);
    if (start == ISW_GO_ON && (named == 0 || named == 1) && keeps_crashing(named)) start = ISW_GIVE_UP;
    if (start == ISW_GO_ON && (named == 0 || named == 1)) {
        // ESP-IDF's function undoes an update that sleeps before it is confirmed. This is for the start before that: it notes
        // nothing about an update on trial, so the first wake after it is confirmed checks the whole image.
        slot_named(bs, &on_trial);
        going_on.offset = on_trial ? 0 : bs->ota[named].offset;
        going_on.quick = esp_rom_get_reset_reason(0) == RESET_REASON_CORE_DEEP_SLEEP && isw_checked(kept, named);
    }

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

// The slot that otadata names, read without a write, and whether that is an update that did not say yet that it works.
static int slot_named(const bootloader_state_t *bs, bool *on_trial)
{
    esp_ota_select_entry_t entries[2];
    if (!bs->ota_info.offset || bootloader_common_read_otadata(&bs->ota_info, entries) != ESP_OK) return INVALID_INDEX;
    int active = bootloader_common_get_active_otadata(entries);
    *on_trial = active >= 0 && entries[active].ota_state == ESP_OTA_IMG_PENDING_VERIFY;
    return active < 0 ? INVALID_INDEX : (int)((entries[active].ota_seq - 1) % bs->app_count);
}

// The count is in a register that ESP-IDF v5.5.5 calls reserved and does not use. Only a reset of the RTC domain clears it:
// a power-on, or the RTC watchdog, which guards a firmware until it has come up.
static bool keeps_crashing(int slot)
{
    uint32_t now = (uint32_t)(rtc_time_get() / SOC_CLK_RC_SLOW_FREQ_APPROX);
    soc_reset_reason_t reason = esp_rom_get_reset_reason(0);
    bool crashed = isw_crash_was_one((int)reason, REG_READ(RTC_RESET_CAUSE_REG)), woke = reason == RESET_REASON_CORE_DEEP_SLEEP;
    uint32_t kept = REG_READ(RTC_CNTL_STORE0_REG), word = isw_crash_count(kept, crashed, woke, slot, now);
    // A firmware's own word is not even written back: its program on the ULP may be running, and change it meanwhile.
    if (word != kept) REG_WRITE(RTC_CNTL_STORE0_REG, word);
    return isw_crash_too_many(word);
}

// ESP-IDF reads and hashes the whole image before it starts it, which takes long for one of some MB. After a sleep that is not
// done again for an image that this loader checked at an earlier start and that ran since. Its header and its segments are
// looked at all the same. ESP-IDF's own way for this keeps its note in memory that a firmware may use.
esp_err_t __real_bootloader_load_image(const esp_partition_pos_t *part, esp_image_metadata_t *data);
esp_err_t __wrap_bootloader_load_image(const esp_partition_pos_t *part, esp_image_metadata_t *data)
{
    bool ours = going_on.offset && part->offset == going_on.offset;
    esp_err_t result = ours && going_on.quick ? bootloader_load_image_no_verify(part, data) : ESP_FAIL;
    if (result != ESP_OK) result = __real_bootloader_load_image(part, data);
    if (result == ESP_OK && ours) {
        // As in keeps_crashing, a firmware's own word is not written back.
        uint32_t word = REG_READ(RTC_CNTL_STORE0_REG);
        if (isw_checked_yes(word) != word) REG_WRITE(RTC_CNTL_STORE0_REG, isw_checked_yes(word));
    }
    return result;
}

#if CONFIG_LIBC_NEWLIB
// Return global reent struct if any newlib functions are linked to bootloader
struct _reent *__getreent(void)
{
    return _GLOBAL_REENT;
}
#endif
