#include "isw_record.h"

#include <string.h>

#include "isw_crc.h"

enum {
    AT_VERSION = 4,
    AT_LENGTH = 6,
    AT_SEQUENCE = 8,
    AT_CHOSEN = 12,
    AT_MODE = 13,
    AT_FAILED = 14,
    AT_LAYOUT = 15,
    AT_OTADATA = 16,
    AT_SLOTS = 24,
    SLOT_BYTES = 96,
    AT_CRC = AT_SLOTS + 2 * SLOT_BYTES,
};
_Static_assert(AT_CRC + 4 == ISW_RECORD_BYTES, "the fields fill the record");

static const uint8_t magic[4] = {'I', 'S', 'W', 'R'};

static void put16(uint8_t *at, uint16_t v)
{
    at[0] = (uint8_t)v;
    at[1] = (uint8_t)(v >> 8);
}

static void put32(uint8_t *at, uint32_t v)
{
    put16(at, (uint16_t)v);
    put16(at + 2, (uint16_t)(v >> 16));
}

static uint16_t get16(const uint8_t *at)
{
    return (uint16_t)(at[0] | at[1] << 8);
}

static uint32_t get32(const uint8_t *at)
{
    return get16(at) | (uint32_t)get16(at + 2) << 16;
}

bool isw_record_encode(const isw_record_t *record, uint8_t out[ISW_RECORD_BYTES])
{
    if (record->chosen > 1 || record->mode > ISW_MODE_ALWAYS_ASK) return false;

    memcpy(out, magic, sizeof magic);
    put16(out + AT_VERSION, ISW_RECORD_VERSION);
    put16(out + AT_LENGTH, ISW_RECORD_BYTES);
    put32(out + AT_SEQUENCE, record->sequence);
    out[AT_CHOSEN] = record->chosen;
    out[AT_MODE] = record->mode;
    out[AT_FAILED] = record->failed_starts;
    out[AT_LAYOUT] = record->layout_changed ? 1 : 0;
    for (int i = 0; i < 2; i++) {
        uint8_t *slot = out + AT_SLOTS + i * SLOT_BYTES;
        put32(out + AT_OTADATA + 4 * i, record->otadata_seen[i]);
        memcpy(slot, record->slot[i].name, 32);
        memcpy(slot + 32, record->slot[i].version, 32);
        memcpy(slot + 64, record->slot[i].sha256, 32);
    }
    put32(out + AT_CRC, isw_crc32(out, AT_CRC));
    return true;
}

isw_sector_state_t isw_record_decode(const uint8_t *sector, size_t size, isw_record_t *record)
{
    if (size < ISW_RECORD_BYTES || memcmp(sector, magic, sizeof magic) != 0) return ISW_SECTOR_UNUSABLE;

    uint16_t version = get16(sector + AT_VERSION), length = get16(sector + AT_LENGTH);
    if (version < ISW_RECORD_VERSION || length < AT_SEQUENCE + 4 || length > size) return ISW_SECTOR_UNUSABLE;
    // Before the version is believed: a changed bit in it must not look like a later version.
    if (get32(sector + length - 4) != isw_crc32(sector, length - 4u)) return ISW_SECTOR_UNUSABLE;
    if (version > ISW_RECORD_VERSION) return ISW_SECTOR_LATER;

    if (length != ISW_RECORD_BYTES || sector[AT_CHOSEN] > 1 || sector[AT_MODE] > ISW_MODE_ALWAYS_ASK ||
        sector[AT_LAYOUT] > 1) {
        return ISW_SECTOR_UNUSABLE;
    }
    record->sequence = get32(sector + AT_SEQUENCE);
    record->chosen = sector[AT_CHOSEN];
    record->mode = sector[AT_MODE];
    record->failed_starts = sector[AT_FAILED];
    record->layout_changed = sector[AT_LAYOUT] == 1;
    for (int i = 0; i < 2; i++) {
        const uint8_t *slot = sector + AT_SLOTS + i * SLOT_BYTES;
        record->otadata_seen[i] = get32(sector + AT_OTADATA + 4 * i);
        memcpy(record->slot[i].name, slot, 32);
        memcpy(record->slot[i].version, slot + 32, 32);
        memcpy(record->slot[i].sha256, slot + 64, 32);
    }
    return ISW_SECTOR_VALID;
}

// Holds when the number wraps around to 0, too.
static bool newer(uint32_t a, uint32_t b)
{
    return a != b && a - b < 0x80000000u;
}

isw_answer_t isw_record_choose(const uint8_t *sector0, const uint8_t *sector1, size_t size)
{
    isw_answer_t answer = {.found = ISW_FOUND_NONE, .current = -1};
    isw_record_t second = {0};
    isw_sector_state_t a = isw_record_decode(sector0, size, &answer.record);
    isw_sector_state_t b = isw_record_decode(sector1, size, &second);

    if (a == ISW_SECTOR_VALID) answer.current = 0;
    // With equal numbers the first sector counts.
    if (b == ISW_SECTOR_VALID && (answer.current != 0 || newer(second.sequence, answer.record.sequence))) {
        answer.current = 1;
        answer.record = second;
    }
    bool later = a == ISW_SECTOR_LATER || b == ISW_SECTOR_LATER;
    if (answer.current >= 0) {
        answer.found = later ? ISW_FOUND_BESIDE_LATER : ISW_FOUND;
    } else if (later) {
        answer.found = ISW_FOUND_ONLY_LATER;
    }
    answer.next = answer.current == 0 ? 1 : 0;
    return answer;
}

uint32_t isw_record_next_sequence(const isw_answer_t *answer)
{
    return answer->current < 0 ? 1 : answer->record.sequence + 1;
}
