#include "isw_put_back.h"

#include <string.h>

#include "isw_undone.h"

static bool same_name(const char a[32], const char b[32])
{
    return a[0] && memcmp(a, b, 32) == 0;
}

int isw_put_back_slot(const isw_record_t *record, const isw_put_back_t *now)
{
    if (!now->ours || !record->layout_changed || !record->displaced[0]) return -1;
    if (now->on_trial || now->fails || now->last < 0 || now->last > 1 || !now->usable[now->last]) return -1;
    int slot = 1 - now->last;
    return !now->usable[slot] || same_name(record->slot[slot].name, record->slot[now->last].name) ? slot : -1;
}

int isw_put_back_begun(const isw_record_t *record)
{
    for (int i = 0; record->layout_changed && i < 2; i++) {
        if (same_name(record->displaced, record->slot[i].name)) return i;
    }
    return -1;
}

void isw_put_back_name(isw_record_t *record, int slot, const isw_identity_t *is)
{
    record->slot[slot] = *is;
    isw_undone_forget(record, slot);
}

isw_copy_t isw_put_back_compare(const isw_record_t *record, const isw_image_t *image)
{
    static const uint8_t unknown[32];
    if (!image->has_sha256 || memcmp(record->displaced_sha256, unknown, 32) == 0) return ISW_COPY_UNKNOWN;
    return memcmp(record->displaced_sha256, image->sha256, 32) == 0 ? ISW_COPY_SAME : ISW_COPY_ANOTHER;
}

void isw_put_back_done(isw_record_t *record)
{
    record->layout_changed = false;
    memset(record->displaced, 0, sizeof record->displaced);
    memset(record->displaced_sha256, 0, sizeof record->displaced_sha256);
}

void isw_put_back_file(const char name[32], char out[ISW_FILE_NAME_ROOM])
{
    static const char end[] = ".bin";
    int length = 0;
    bool gap = false;
    for (int i = 0; i < 32 && name[i]; i++) {
        char c = name[i];
        if (c >= 'A' && c <= 'Z') c = (char)(c - 'A' + 'a');
        if (!((c >= 'a' && c <= 'z') || (c >= '0' && c <= '9'))) {
            gap = true;
            continue;
        }
        int more = gap && length ? 2 : 1;
        if (length + more > ISW_FILE_NAME_ROOM - (int)sizeof end) break;
        if (more == 2) out[length++] = '-';
        out[length++] = c;
        gap = false;
    }
    if (length) memcpy(out + length, end, sizeof end);
    else out[0] = 0;
}
