#include "isw_table.h"

#include <stdbool.h>
#include <string.h>

#include "isw_bytes.h"

enum { ENTRY = 32, SECTOR = 4096 };

static bool all(const uint8_t *bytes, uint8_t value)
{
    for (int i = 0; i < ENTRY; i++) {
        if (bytes[i] != value) return false;
    }
    return true;
}

isw_table_state_t isw_table_read(const uint8_t *bytes, size_t size, uint32_t flash_size, isw_table_t *table)
{
    isw_table_state_t state = ISW_TABLE_OK;
    bool md5 = false;
    table->count = 0;
    for (size_t at = 0; at + ENTRY <= size; at += ENTRY) {
        const uint8_t *e = bytes + at;
        if (all(e, 0xFF)) return at == 0 ? ISW_TABLE_EMPTY : state;
        if (md5) return ISW_TABLE_DAMAGED; // nothing follows the MD5
        if (e[0] == 0xEB && e[1] == 0xEB) {
            md5 = true;
            continue;
        }
        if (e[0] != 0xAA || e[1] != 0x50 || table->count == ISW_TABLE_ENTRIES) return ISW_TABLE_DAMAGED;

        isw_partition_t *p = &table->entry[table->count];
        p->type = e[2];
        p->subtype = e[3];
        p->offset = isw_get32(e + 4);
        p->size = isw_get32(e + 8);
        memcpy(p->label, e + 12, 16);
        p->label[16] = 0;
        if (p->size == 0 || p->offset % SECTOR != 0 || p->offset > flash_size || p->size > flash_size - p->offset) {
            if (state == ISW_TABLE_OK) state = ISW_TABLE_OUTSIDE;
            continue;
        }
        for (int i = 0; i < table->count; i++) {
            const isw_partition_t *o = &table->entry[i];
            bool overlap = p->offset < o->offset + o->size && o->offset < p->offset + p->size;
            if (overlap && state == ISW_TABLE_OK) state = ISW_TABLE_OVERLAP;
        }
        table->count++;
    }
    return ISW_TABLE_DAMAGED;
}

const isw_partition_t *isw_table_find(const isw_table_t *table, uint8_t type, uint8_t subtype)
{
    for (int i = 0; i < table->count; i++) {
        if (table->entry[i].type == type && table->entry[i].subtype == subtype) return &table->entry[i];
    }
    return NULL;
}
