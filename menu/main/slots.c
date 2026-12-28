#include "slots.h"

#include <stdio.h>
#include <string.h>

#include "esp_ota_ops.h"
#include "esp_partition.h"
#include "isw_image.h"
#include "isw_record.h"
#include "isw_version.h"

extern const char rules[] asm("_binary_firmwares_txt_start"); // ends with a zero byte

static uint8_t sectors[2][ISW_SECTOR_BYTES];
static isw_answer_t kept;
static const esp_partition_t *slots[2];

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
    if (changed && kept.found == ISW_FOUND) write_record();
}

void slots_open(slot_text_t text[2], bool usable[2])
{
    read_record();
    look_at_slots(text, usable);
}

int slots_last(void)
{
    const esp_partition_t *named = esp_ota_get_boot_partition();
    for (int i = 0; named && i < 2; i++) {
        if (slots[i] && slots[i]->address == named->address) return i;
    }
    return -1;
}

// otadata comes first, because the loader goes by it: after a cut before the record is written, the chosen slot starts
// all the same.
bool slots_choose(int slot, int last)
{
    if (slot != last && esp_ota_set_boot_partition(slots[slot]) != ESP_OK) return false;
    if (isw_record_must_write(&kept, slot, last)) {
        kept.record.chosen = (uint8_t)slot;
        write_record();
    }
    return true;
}

const char *slots_label(int slot)
{
    return slots[slot]->label;
}
