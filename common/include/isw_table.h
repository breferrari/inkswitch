#pragma once

#include <stddef.h>
#include <stdint.h>

// A partition table as ESP-IDF writes it, from its bytes.
#define ISW_TABLE_BYTES 0xC00
#define ISW_TABLE_ENTRIES 95

typedef struct {
    uint8_t type;
    uint8_t subtype;
    uint32_t offset;
    uint32_t size;
    char label[17];
} isw_partition_t;

typedef struct {
    int count;
    isw_partition_t entry[ISW_TABLE_ENTRIES];
} isw_table_t;

typedef enum {
    ISW_TABLE_OK, // the first fault otherwise
    ISW_TABLE_EMPTY,   // erased
    ISW_TABLE_DAMAGED, // an entry that is none, or no end
    ISW_TABLE_OUTSIDE, // a partition that begins or ends outside the flash, or not on a sector
    ISW_TABLE_OVERLAP,
} isw_table_state_t;

// `size` is ISW_TABLE_BYTES or less, and `flash_size` is what the chip says and not what an image header says.
// With a fault, `table` still has every partition that could be read and lies in the flash, because a table that is only
// odd must not keep a reader from starting. The table's own MD5 is not checked: ESP-IDF does that before it starts
// anything, and whoever decides a write from a table has to do it too.
isw_table_state_t isw_table_read(const uint8_t *bytes, size_t size, uint32_t flash_size, isw_table_t *table);

// The first partition of that type and subtype, or NULL.
const isw_partition_t *isw_table_find(const isw_table_t *table, uint8_t type, uint8_t subtype);
