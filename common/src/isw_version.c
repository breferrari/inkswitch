#include "isw_version.h"

#include "isw_undone.h"

#include <string.h>

#define BLOCK 4096
#define MARK_MAX 64
// Kept from one block to the next, so that a text across the border is seen whole. A multiple of 4.
#define OVERLAP 128
_Static_assert(OVERLAP >= MARK_MAX + 33, "a mark and the version behind it fit the overlap");

typedef struct {
    const char *at;
    size_t length;
} text_t;

static bool is(text_t text, const char *with, size_t max)
{
    size_t length = 0;
    while (length < max && with[length]) length++;
    return text.length == length && memcmp(text.at, with, length) == 0;
}

// The next text in quotes on the line. False if there is none.
static bool quoted(const char **at, const char *end, text_t *out)
{
    const char *open = memchr(*at, '"', (size_t)(end - *at));
    if (!open) return false;
    const char *close = memchr(open + 1, '"', (size_t)(end - open - 1));
    if (!close) return false;
    *out = (text_t){open + 1, (size_t)(close - open - 1)};
    *at = close + 1;
    return true;
}

// The rule of this kind whose first text is `key`. `second` may be NULL for a kind with one text.
static bool rule(const char *rules, const char *kind, const char *key, size_t key_max, text_t *second)
{
    const char *end = rules + strlen(rules);
    size_t kind_length = strlen(kind);
    while (rules < end) {
        const char *stop = memchr(rules, '\n', (size_t)(end - rules));
        if (!stop) stop = end;
        const char *at = rules + kind_length;
        text_t first;
        if ((size_t)(stop - rules) > kind_length && memcmp(rules, kind, kind_length) == 0 && quoted(&at, stop, &first) &&
            is(first, key, key_max) && (!second || quoted(&at, stop, second))) {
            return true;
        }
        rules = stop < end ? stop + 1 : end;
    }
    return false;
}

static bool digit(uint8_t c)
{
    return c >= '0' && c <= '9';
}

// A version begins with a digit, or a "v" and a digit, and ends at a space or at anything that is not printable.
static bool take(const uint8_t *at, size_t left, char out[33])
{
    size_t length = 0;
    while (length < left && at[length] > ' ' && at[length] < 0x7F) length++;
    if (length == left || length > 32) return false;
    if (!(length && digit(at[0])) && !(length > 1 && at[0] == 'v' && digit(at[1]))) return false;
    memcpy(out, at, length);
    out[length] = 0;
    return true;
}

static bool search(isw_read_t read, void *context, uint32_t length, text_t mark, char out[33])
{
    static uint8_t bytes[OVERLAP + BLOCK];
    size_t kept = 0;
    if (!mark.length || mark.length > MARK_MAX) return false;
    for (uint32_t offset = 0; offset < length;) {
        size_t some = length - offset < BLOCK ? (length - offset) & ~3u : BLOCK;
        if (!some || !read(context, offset, bytes + kept, some)) return false;
        offset += some;
        size_t have = kept + some;
        for (size_t i = 0; i + mark.length < have; i++) {
            const uint8_t *found = memchr(bytes + i, mark.at[0], have - mark.length - i);
            if (!found) break;
            i = (size_t)(found - bytes);
            if (memcmp(found, mark.at, mark.length) == 0 &&
                take(found + mark.length, have - i - mark.length, out)) {
                return true;
            }
        }
        kept = have < OVERLAP ? have : OVERLAP;
        memmove(bytes, bytes + have - kept, kept);
    }
    return false;
}

bool isw_version_is_library(const char *rules, const char name[32])
{
    return rule(rules, "library ", name, 32, NULL);
}

void isw_version_find(isw_read_t read, void *context, const isw_image_t *image, const char *rules,
                      const char name[32], char out[33])
{
    text_t mark;
    out[0] = 0;
    if (rule(rules, "version ", name, 32, &mark)) {
        // Not the app description after all: for this firmware it is known to say something else.
        search(read, context, image->length, mark, out);
    } else if (image->name[0] && !isw_version_is_library(rules, image->name)) {
        memcpy(out, image->version, 33);
    }
}

bool isw_identity_update(isw_read_t read, void *context, const isw_image_t *image, const char *rules,
                         isw_answer_t *answer, int slot)
{
    isw_identity_t *now = &answer->record.slot[slot];
    const isw_identity_t *other = &answer->record.slot[1 - slot];
    bool recorded = answer->current >= 0;
    // An image without a SHA-256 has zeros in the record. It cannot be told from another one without.
    bool named = image->has_sha256 || now->name[0];

    isw_identity_t is = {0};
    if (recorded && named && memcmp(now->sha256, image->sha256, 32) == 0) {
        is = *now;
    } else if (recorded && image->has_sha256 && memcmp(other->sha256, image->sha256, 32) == 0) {
        is = *other;
    } else {
        if (recorded) memcpy(is.name, answer->record.slot[answer->record.chosen].name, 32);
        else if (!isw_version_is_library(rules, image->name)) memcpy(is.name, image->name, 32);
        memcpy(is.sha256, image->sha256, 32);
    }
    // The installer leaves the version to this.
    if (!image->has_sha256 || !is.version[0]) {
        char version[33] = {0};
        isw_version_find(read, context, image, rules, is.name, version);
        memcpy(is.version, version, 32);
    }
    if (memcmp(now, &is, sizeof is) == 0) return false;
    // A firmware is lost if neither slot has its name any more. The first one that was lost is the one to tell of.
    isw_record_t *record = &answer->record;
    bool lost = recorded && now->name[0] && memcmp(now->name, is.name, 32) != 0 && memcmp(now->name, other->name, 32) != 0;
    if (lost && !record->layout_changed) {
        record->layout_changed = true;
        memcpy(record->displaced, now->name, 32);
        memcpy(record->displaced_sha256, now->sha256, 32);
    }
    // The version alone may have changed, as at the first opening after an install.
    if (memcmp(now->sha256, is.sha256, 32) != 0) isw_undone_forget(record, slot);
    *now = is;
    return true;
}
