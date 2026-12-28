#include "slots.h"

#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "bootloader_common.h"
#include "esp_flash_partitions.h"
#include "esp_ota_ops.h"
#include "esp_partition.h"
#include "isw_image.h"
#include "isw_record.h"
#include "isw_undone.h"
#include "isw_version.h"

#ifdef CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE
#error "esp_ota_set_boot_partition() would put each choice of the owner on trial, and the loader would undo it"
#endif

extern const char rules[] asm("_binary_firmwares_txt_start"); // ends with a zero byte

static uint8_t sectors[2][ISW_SECTOR_BYTES];
static isw_answer_t kept;
static const esp_partition_t *slots[2];
static const esp_partition_t *otadata;
static esp_ota_select_entry_t entries[2];
static int undone = -1;   // the entry of an update that was undone and is news, or -1
static int on_trial = -1; // the entry of an update that was started once and is not confirmed, or -1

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

// The entries as they are in the flash now, for the rules in common/.
static bool read_entries(isw_entry_t out[2])
{
    for (int i = 0; i < 2; i++) {
        esp_ota_select_entry_t it;
        if (!otadata || esp_partition_read(otadata, (size_t)i * otadata->erase_size, &it, sizeof it) != ESP_OK) return false;
        bool whole = it.ota_seq != UINT32_MAX && it.crc == bootloader_common_ota_select_crc(&it);
        out[i] = (isw_entry_t){.sequence = it.ota_seq,
                               .state = !whole                                 ? ISW_ENTRY_NONE
                                        : it.ota_state == ESP_OTA_IMG_ABORTED ? ISW_ENTRY_ABORTED
                                        : it.ota_state == ESP_OTA_IMG_INVALID ? ISW_ENTRY_INVALID
                                                                              : ISW_ENTRY_COUNTS};
    }
    return true;
}

// `told` is the entry of an update that the owner has just heard of, or -1. Before otadata was looked at, what the record
// says of it stays.
static void write_record(int told)
{
    static uint8_t bytes[ISW_RECORD_BYTES];
    const esp_partition_t *place = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ISW_RECORD_SUBTYPE, NULL);
    isw_entry_t now[2];
    if (read_entries(now)) isw_undone_keep(&kept.record, now, told);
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
static void look_at_slots(slot_text_t text[2], bool usable[2])
{
    bool changed = false;
    for (int i = 0; i < 2; i++) {
        isw_image_t image;
        isw_image_state_t state = ISW_IMAGE_NONE;
        slots[i] = esp_partition_find_first(ESP_PARTITION_TYPE_APP, ESP_PARTITION_SUBTYPE_APP_OTA_0 + i, NULL);
        if (slots[i]) state = isw_image_read(read_slot, (void *)slots[i], slots[i]->size, &image);
        usable[i] = state == ISW_IMAGE_OK || state == ISW_IMAGE_NO_DETAILS;
        if (!usable[i]) {
            strcpy(text[i].name, state == ISW_IMAGE_BROKEN ? "Damaged" : "Empty");
            continue;
        }
        changed |= isw_identity_update(read_slot, (void *)slots[i], &image, rules, &kept, i);
        memcpy(text[i].name, kept.record.slot[i].name, 32);
        memcpy(text[i].version, kept.record.slot[i].version, 32);
        if (!text[i].name[0]) snprintf(text[i].name, sizeof text[i].name, "Firmware %d", i + 1);
        printf("menu: %s is \"%s\" \"%s\"\n", slots[i]->label, text[i].name, text[i].version);
    }
    if (changed && kept.found == ISW_FOUND) write_record(-1);
}

void slots_open(slot_text_t text[2], bool usable[2])
{
    read_record();
    look_at_slots(text, usable);
}

static int slot_of(int entry)
{
    return entry < 0 ? -1 : (int)((entries[entry].ota_seq - 1) % 2);
}

void slots_look_at_otadata(slots_named_t *named)
{
    *named = (slots_named_t){.last = -1, .unconfirmed = -1};
    otadata = esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_OTA, NULL);
    for (int i = 0; i < 2; i++) {
        size_t at = otadata ? (size_t)i * otadata->erase_size : 0;
        if (!otadata || esp_partition_read(otadata, at, &entries[i], sizeof entries[i]) != ESP_OK) return;
    }
    isw_entry_t now[2];
    if (read_entries(now)) {
        undone = isw_undone_entry(now);
        if (kept.found == ISW_FOUND && isw_undone_is_over(&kept.record, now)) write_record(-1);
    }
    if (!isw_undone_is_news(&kept.record, now, undone)) undone = -1;
    if (undone >= 0 && kept.found != ISW_FOUND) {
        // It could not be remembered, and would be said at each opening.
        printf("menu: an update was undone, and there is no record to keep that\n");
        undone = -1;
    }
    named->undone = undone >= 0;
    named->went_back = named->undone && now[undone].state == ISW_ENTRY_INVALID;
    int active = bootloader_common_get_active_otadata(entries); // it passes over an entry with a wrong CRC
    if (active >= 0 && entries[active].ota_state == ESP_OTA_IMG_PENDING_VERIFY) {
        // The loader undoes this one at its next start, and goes by the other entry.
        on_trial = active;
        named->unconfirmed = slot_of(active);
        entries[active].ota_state = ESP_OTA_IMG_ABORTED;
        active = bootloader_common_get_active_otadata(entries);
    }
    named->last = slot_of(active);
}

// The image gets its trial once more. NEW is 0, so this only clears a bit, and needs no erase.
static bool try_again(void)
{
    const uint32_t state = ESP_OTA_IMG_NEW;
    size_t at = (size_t)on_trial * otadata->erase_size + offsetof(esp_ota_select_entry_t, ota_state);
    return esp_partition_write(otadata, at, &state, sizeof state) == ESP_OK;
}

// otadata comes first, because the loader goes by it: after a cut before the record is written, the chosen slot starts
// all the same.
bool slots_choose(int slot, int last)
{
    if (on_trial >= 0 && slot == slot_of(on_trial)) {
        if (!try_again()) return false;
    } else if (slot != last && esp_ota_set_boot_partition(slots[slot]) != ESP_OK) {
        return false;
    }
    if (isw_record_must_write(&kept, slot, last)) {
        kept.record.chosen = (uint8_t)slot;
        write_record(-1);
    }
    return true;
}

void slots_told(void)
{
    if (undone >= 0) write_record(undone);
}

const char *slots_displaced(void)
{
    static char name[33];
    memcpy(name, kept.record.displaced, 32);
    return kept.record.layout_changed ? name : NULL;
}

const char *slots_label(int slot)
{
    return slots[slot]->label;
}
