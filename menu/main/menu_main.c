#include <stdio.h>
#include <string.h>

#include "driver/gpio.h"
#include "driver/rtc_io.h"
#include "esp_ota_ops.h"
#include "esp_partition.h"
#include "esp_sleep.h"
#include "esp_system.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "isw_image.h"
#include "isw_menu.h"
#include "isw_record.h"
#include "isw_version.h"
#include "panel.h"
#include "screen.h"
#include ISW_BOARD_FILE

#define TICK_MS 20
#define STUCK_MS (10 * 1000) // a key that is down for so long does not hold the reader up
#define KEYS (1ULL << ISW_PIN_PREVIOUS | 1ULL << ISW_PIN_NEXT | 1ULL << ISW_PIN_POWER)

extern const char rules[] asm("_binary_firmwares_txt_start");

static uint8_t sectors[2][ISW_SECTOR_BYTES];
static isw_answer_t kept;
static const esp_partition_t *slots[2];
static screen_slot_t shown[2];

static void read_record(void)
{
    const esp_partition_t *place = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ISW_RECORD_SUBTYPE, NULL);
    kept = (isw_answer_t){.current = -1};
    if (!place || esp_partition_read(place, 0, sectors, sizeof sectors) != ESP_OK) {
        printf("menu record: cannot be read\n");
        return;
    }
    kept = isw_record_choose(sectors[0], sectors[1], ISW_SECTOR_BYTES);
    printf("menu record: found %d", (int)kept.found);
    if (kept.current >= 0) printf(", sector %d, chosen %d", kept.current, kept.record.chosen);
    printf("\n");
}

static void write_record(void)
{
    static uint8_t bytes[ISW_RECORD_BYTES];
    const esp_partition_t *place = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ISW_RECORD_SUBTYPE, NULL);
    const esp_partition_t *otadata =
        esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_OTA, NULL);
    for (int i = 0; otadata && i < 2; i++) {
        esp_partition_read(otadata, (size_t)i * otadata->erase_size, &kept.record.otadata_seen[i], 4);
    }
    kept.record.sequence = isw_record_next_sequence(&kept);
    size_t at = (size_t)kept.next * ISW_SECTOR_BYTES;
    if (!place || !isw_record_encode(&kept.record, bytes) ||
        esp_partition_erase_range(place, at, ISW_SECTOR_BYTES) != ESP_OK ||
        esp_partition_write(place, at, bytes, sizeof bytes) != ESP_OK) {
        printf("menu: the record was not written\n");
        return;
    }
    kept.found = ISW_FOUND;
    kept.current = kept.next;
    kept.next = 1 - kept.next;
}

static bool read_slot(void *slot, uint32_t offset, void *out, size_t length)
{
    return esp_partition_read(slot, offset, out, length) == ESP_OK;
}

// What the slots hold, and what to call it. Writes the record if it knew another image and is one of ours: a record of a
// later version is overwritten only for a choice.
static void look_at_slots(bool usable[2])
{
    bool changed = false;
    for (int i = 0; i < 2; i++) {
        isw_image_t image;
        isw_image_state_t state = ISW_IMAGE_NONE;
        slots[i] = esp_partition_find_first(ESP_PARTITION_TYPE_APP, ESP_PARTITION_SUBTYPE_APP_OTA_0 + i, NULL);
        if (slots[i]) state = isw_image_read(read_slot, (void *)slots[i], slots[i]->size, &image);
        usable[i] = state == ISW_IMAGE_OK || state == ISW_IMAGE_NO_DETAILS;
        if (!usable[i]) {
            strcpy(shown[i].name, state == ISW_IMAGE_BROKEN ? "Damaged" : "Empty");
            continue;
        }
        changed |= isw_identity_update(read_slot, (void *)slots[i], &image, rules, strlen(rules), &kept, i);
        memcpy(shown[i].name, kept.record.slot[i].name, 32);
        memcpy(shown[i].version, kept.record.slot[i].version, 32);
        if (!shown[i].name[0]) snprintf(shown[i].name, sizeof shown[i].name, "Firmware %d", i + 1);
        printf("menu: %s is \"%s\" \"%s\"\n", slots[i]->label, shown[i].name, shown[i].version);
    }
    if (changed && kept.found == ISW_FOUND) write_record();
}

// The slot that otadata names, which is what the loader goes by, or -1.
static int slot_used_last(void)
{
    const esp_partition_t *named = esp_ota_get_boot_partition();
    for (int i = 0; named && i < 2; i++) {
        if (slots[i] && slots[i]->address == named->address) return i;
    }
    return -1;
}

// A firmware holds pins at their level for its sleep, and that outlives the wake. The menu app may run right after one.
static void release_held_pins(void)
{
    static const gpio_num_t pins[] = {
        ISW_PIN_PREVIOUS, ISW_PIN_NEXT, ISW_PIN_POWER, ISW_PIN_RAIL, ISW_PIN_SCLK, ISW_PIN_MOSI,
        ISW_PIN_CS, ISW_PIN_DC, ISW_PIN_RESET, ISW_PIN_BUSY,
    };
    gpio_deep_sleep_hold_dis();
    for (size_t i = 0; i < sizeof pins / sizeof *pins; i++) gpio_hold_dis(pins[i]);
}

static isw_key_t key_held(void)
{
    if (!gpio_get_level(ISW_PIN_POWER)) return ISW_KEY_SELECT;
    if (!gpio_get_level(ISW_PIN_NEXT)) return ISW_KEY_NEXT;
    if (!gpio_get_level(ISW_PIN_PREVIOUS)) return ISW_KEY_PREVIOUS;
    return ISW_KEY_NONE;
}

// So that one press counts once, and that the firmware that starts next does not take it for its own.
// False if a key stays down.
static bool wait_for_release(void)
{
    for (int up = 0, waited = 0; up < 3; waited += TICK_MS) {
        if (waited >= STUCK_MS) return false;
        vTaskDelay(pdMS_TO_TICKS(TICK_MS));
        up = key_held() == ISW_KEY_NONE ? up + 1 : 0;
    }
    return true;
}

// A key counts when it is held for two looks.
static isw_key_t next_key(void)
{
    isw_key_t key = key_held();
    vTaskDelay(pdMS_TO_TICKS(TICK_MS));
    return key == key_held() ? key : ISW_KEY_NONE;
}

// Returns only if the image cannot be started. otadata comes first, because the loader goes by it: after a cut before
// the record is written, the chosen slot starts all the same.
static void start(int slot, int last)
{
    if (slot != last && esp_ota_set_boot_partition(slots[slot]) != ESP_OK) {
        printf("menu: %s cannot start\n", slots[slot]->label);
        return;
    }
    if (kept.current < 0 ? slot != last : kept.record.chosen != slot) {
        kept.record.chosen = (uint8_t)slot;
        write_record();
    }
    panel_close();
    wait_for_release();
    printf("menu: start %s\n", slots[slot]->label);
    fflush(stdout);
    esp_restart();
}

static void sleep_until_power(void)
{
    panel_close();
    bool wakes = wait_for_release();
    printf("menu: sleep\n");
    fflush(stdout);
    esp_sleep_pd_config(ESP_PD_DOMAIN_RTC_PERIPH, ESP_PD_OPTION_ON); // for the pull-up
    rtc_gpio_pullup_en(ISW_PIN_POWER);
    rtc_gpio_pulldown_dis(ISW_PIN_POWER);
    // With a key that is stuck the reader would wake at once, for ever. Reset still wakes it.
    if (wakes) esp_sleep_enable_ext1_wakeup_io(1ULL << ISW_PIN_POWER, ESP_EXT1_WAKEUP_ANY_LOW);
    esp_deep_sleep_start();
}

void app_main(void)
{
    static char message[64];
    bool usable[2];
    isw_menu_t menu;

    printf("inkswitch boot menu\n");
    release_held_pins();
    gpio_config_t keys = {.pin_bit_mask = KEYS, .mode = GPIO_MODE_INPUT, .pull_up_en = GPIO_PULLUP_ENABLE};
    gpio_config(&keys);
    read_record();
    look_at_slots(usable);
    int last = slot_used_last();

    // The loader opens the menu by itself only after a reset by hand. These two are what ESP-IDF v5.5.5 makes of the
    // three reasons that it takes for one. So after any other, the slot used last did not start.
    esp_reset_reason_t reason = esp_reset_reason();
    bool by_hand = reason == ESP_RST_POWERON || reason == ESP_RST_USB;
    if (last < 0 || !usable[last]) {
        printf("menu: nothing to start\n");
    } else if (!by_hand) {
        printf("menu: %s does not start\n", slots[last]->label);
        snprintf(message, sizeof message, "%.20s does not start.", shown[last].name);
    }
    isw_menu_begin(&menu, usable, last, by_hand);

    bool visible = panel_open();
    screen_show(&menu, shown, last, message);
    printf("menu: shown\n");
    wait_for_release(); // of the hand that started the reader
    printf("menu: ready\n");

    for (TickType_t before = xTaskGetTickCount();;) {
        // Without a picture nobody can know what a key would do.
        isw_key_t key = next_key();
        if (!visible) key = ISW_KEY_NONE;
        TickType_t now = xTaskGetTickCount();
        isw_do_t todo = isw_menu_step(&menu, key, pdTICKS_TO_MS(now - before));
        before = now;

        if (todo == ISW_DO_START) {
            int slot = menu.at;
            snprintf(message, sizeof message, "Starting %.20s ...", shown[slot].name);
            menu.counting = false;
            screen_show(&menu, shown, last, message);
            start(slot, last);
            usable[slot] = false;
            snprintf(message, sizeof message, "%.20s cannot start.", shown[slot].name);
            isw_menu_begin(&menu, usable, last, by_hand);
            todo = ISW_DO_DRAW;
        }
        if (todo == ISW_DO_SLEEP) {
            screen_show(&menu, shown, last, "Asleep. Power wakes it.");
            sleep_until_power();
        }
        if (todo == ISW_DO_DRAW) {
            screen_show(&menu, shown, last, message);
            printf("menu: at %d\n", menu.at);
        }
        if (key != ISW_KEY_NONE) wait_for_release();
    }
}
