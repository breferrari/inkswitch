#include "isw_record.h"

#include <string.h>

#include "isw_bytes.h"
#include "isw_crc.h"

enum {
    AT_VERSION = 4,
    AT_LENGTH = 6,
    AT_SEQUENCE = 8,
    AT_CHOSEN = 12,
    AT_UNUSED = 13,
    AT_UNUSED_TOO = 14, // for a count of failed starts, which is not kept here now
    AT_LAYOUT = 15,
    AT_OTADATA = 16,
    AT_SLOTS = 24,
    SLOT_BYTES = 96,
    AT_DISPLACED = AT_SLOTS + 2 * SLOT_BYTES,
    AT_CRC = AT_DISPLACED + 32,
    AT_HASH = AT_CRC + 4, // of the displaced firmware, behind the record
    AT_HASH_CRC = AT_HASH + 32,
};
_Static_assert(AT_CRC + 4 == ISW_RECORD_BYTES, "the fields fill the record");
_Static_assert(AT_HASH_CRC + 4 == ISW_RECORD_ROOM, "and the hash is right behind it");

static const uint8_t magic[4] = {'I', 'S', 'W', 'R'};

size_t isw_record_encode(const isw_record_t *record, uint8_t out[ISW_RECORD_ROOM])
{
    static const uint8_t unknown[32];
    if (record->chosen > 1) return 0;

    memcpy(out, magic, sizeof magic);
    isw_put16(out + AT_VERSION, ISW_RECORD_VERSION);
    isw_put16(out + AT_LENGTH, ISW_RECORD_BYTES);
    isw_put32(out + AT_SEQUENCE, record->sequence);
    out[AT_CHOSEN] = record->chosen;
    out[AT_UNUSED] = 0;
    out[AT_UNUSED_TOO] = 0;
    out[AT_LAYOUT] = record->layout_changed ? 1 : 0;
    for (int i = 0; i < 2; i++) {
        uint8_t *slot = out + AT_SLOTS + i * SLOT_BYTES;
        isw_put32(out + AT_OTADATA + 4 * i, record->otadata_seen[i]);
        memcpy(slot, record->slot[i].name, 32);
        memcpy(slot + 32, record->slot[i].version, 32);
        memcpy(slot + 64, record->slot[i].sha256, 32);
    }
    memcpy(out + AT_DISPLACED, record->displaced, 32);
    isw_put32(out + AT_CRC, isw_crc32(out, AT_CRC));
    if (memcmp(record->displaced_sha256, unknown, 32) == 0) return ISW_RECORD_BYTES;
    memcpy(out + AT_HASH, record->displaced_sha256, 32);
    isw_put32(out + AT_HASH_CRC, isw_crc32(out + AT_CRC, AT_HASH_CRC - AT_CRC));
    return ISW_RECORD_ROOM;
}

isw_sector_state_t isw_record_decode(const uint8_t *sector, size_t size, isw_record_t *record)
{
    if (size < ISW_RECORD_BYTES || memcmp(sector, magic, sizeof magic) != 0) return ISW_SECTOR_UNUSABLE;

    uint16_t version = isw_get16(sector + AT_VERSION), length = isw_get16(sector + AT_LENGTH);
    if (version < ISW_RECORD_VERSION || length < AT_SEQUENCE + 4 || length > size) return ISW_SECTOR_UNUSABLE;
    // Before the version is believed: a changed bit in it must not look like a later version.
    if (isw_get32(sector + length - 4) != isw_crc32(sector, length - 4u)) return ISW_SECTOR_UNUSABLE;
    if (version > ISW_RECORD_VERSION) return ISW_SECTOR_LATER;

    if (length != ISW_RECORD_BYTES || sector[AT_CHOSEN] > 1 || sector[AT_UNUSED] > 1 ||
        sector[AT_LAYOUT] > 1) {
        return ISW_SECTOR_UNUSABLE;
    }
    record->sequence = isw_get32(sector + AT_SEQUENCE);
    record->chosen = sector[AT_CHOSEN];
    record->layout_changed = sector[AT_LAYOUT] == 1;
    for (int i = 0; i < 2; i++) {
        const uint8_t *slot = sector + AT_SLOTS + i * SLOT_BYTES;
        record->otadata_seen[i] = isw_get32(sector + AT_OTADATA + 4 * i);
        memcpy(record->slot[i].name, slot, 32);
        memcpy(record->slot[i].version, slot + 32, 32);
        memcpy(record->slot[i].sha256, slot + 64, 32);
    }
    memcpy(record->displaced, sector + AT_DISPLACED, 32);
    // A cut may have left the record whole and this not.
    bool known = size >= ISW_RECORD_ROOM && isw_get32(sector + AT_HASH_CRC) == isw_crc32(sector + AT_CRC, AT_HASH_CRC - AT_CRC);
    memset(record->displaced_sha256, 0, 32);
    if (known) memcpy(record->displaced_sha256, sector + AT_HASH, 32);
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

bool isw_record_must_write(const isw_answer_t *answer, int slot, int last)
{
    return answer->current < 0 ? slot != last : answer->record.chosen != slot;
}
