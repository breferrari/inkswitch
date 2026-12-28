#include "isw_undone.h"

static bool was_undone(const isw_entry_t *it)
{
    return it->state == ISW_ENTRY_ABORTED || it->state == ISW_ENTRY_INVALID;
}

int isw_undone_entry(const isw_entry_t entries[2])
{
    for (int i = 0; i < 2; i++) {
        const isw_entry_t *it = &entries[i], *other = &entries[1 - i];
        if (was_undone(it) && other->state == ISW_ENTRY_COUNTS && it->sequence > other->sequence) return i;
    }
    return -1;
}

bool isw_undone_is_news(const isw_record_t *record, const isw_entry_t entries[2], int entry)
{
    return entry >= 0 && record->otadata_seen[entry] != entries[entry].sequence;
}

void isw_undone_keep(isw_record_t *record, const isw_entry_t entries[2], int told)
{
    for (int i = 0; i < 2; i++) {
        bool known = was_undone(&entries[i]) && (i == told || !isw_undone_is_news(record, entries, i));
        record->otadata_seen[i] = known ? entries[i].sequence : ISW_NOT_TOLD;
    }
}

bool isw_undone_is_over(const isw_record_t *record, const isw_entry_t entries[2])
{
    for (int i = 0; i < 2; i++) {
        if (record->otadata_seen[i] != ISW_NOT_TOLD && !was_undone(&entries[i])) return true;
    }
    return false;
}

void isw_undone_forget(isw_record_t *record, int slot)
{
    for (int i = 0; i < 2; i++) {
        // ESP-IDF starts slot (sequence - 1) modulo the number of slots.
        if ((record->otadata_seen[i] - 1) % 2 == (uint32_t)slot) record->otadata_seen[i] = ISW_NOT_TOLD;
    }
}
