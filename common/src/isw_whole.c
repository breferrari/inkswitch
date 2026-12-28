#include "isw_whole.h"

#include <string.h>

#include "isw_bytes.h"

enum { IMAGE_HEADER = 24, SEGMENT_HEADER = 8, HASH = 32 };

// Tells bytes that cannot be read from an image that is damaged.
typedef struct {
    isw_read_t read;
    void *context;
    bool failed;
} source_t;

static bool read_noting(void *context, uint32_t offset, void *out, size_t length)
{
    source_t *source = context;
    if (source->read(source->context, offset, out, length)) return true;
    source->failed = true;
    return false;
}

static uint32_t least(uint32_t a, uint32_t b)
{
    return a < b ? a : b;
}

// Goes along the bytes of an image, and keeps the XOR of its segments' data.
typedef struct {
    uint32_t at, data_ends, header_ends;
    uint8_t header[SEGMENT_HEADER], segments, sum;
} walk_t;

static void walk(walk_t *w, const uint8_t *bytes, uint32_t length)
{
    for (uint32_t i = 0; i < length; i++, w->at++) {
        if (w->at < w->data_ends) {
            w->sum ^= bytes[i];
        } else if (w->at + SEGMENT_HEADER >= w->header_ends && w->at < w->header_ends) {
            w->header[SEGMENT_HEADER - (w->header_ends - w->at)] = bytes[i];
            if (w->at + 1 < w->header_ends) continue;
            w->data_ends = w->header_ends + isw_get32(w->header + 4);
            w->segments--;
            w->header_ends = w->segments ? w->data_ends + SEGMENT_HEADER : 0;
        }
    }
}

isw_whole_t isw_whole_file(isw_read_t read, void *context, uint32_t file_size, uint32_t slot_size, uint16_t chip,
                           const isw_hash_t *hash, uint8_t *piece, isw_sum_t *sum)
{
    source_t source = {.read = read, .context = context};
    isw_image_t image;
    isw_image_state_t state = isw_image_read(read_noting, &source, file_size, &image);
    if (source.failed) return ISW_WHOLE_UNREADABLE;
    if (state == ISW_IMAGE_NONE) return ISW_WHOLE_NO_FIRMWARE;
    if (state == ISW_IMAGE_BROKEN) return ISW_WHOLE_DAMAGED;
    if (image.chip != chip) return ISW_WHOLE_OTHER_CHIP;
    if (image.length > slot_size) return ISW_WHOLE_TOO_LONG;

    isw_sum_t found = {.length = image.length, .hashed = image.length - (image.has_sha256 ? HASH : 0)};
    walk_t w = {.header_ends = IMAGE_HEADER + SEGMENT_HEADER, .sum = 0xEF};
    uint8_t checksum = 0;
    hash->begin(hash->context);
    for (uint32_t at = 0; at < found.hashed;) {
        uint32_t length = least(ISW_PIECE, found.hashed - at);
        if (!read(context, at, piece, length)) return ISW_WHOLE_UNREADABLE;
        if (at == 0) w.segments = piece[1];
        walk(&w, piece, length);
        hash->add(hash->context, piece, length);
        at += length;
        checksum = piece[length - 1];
    }
    hash->end(hash->context, found.hash);
    if (checksum != w.sum) return ISW_WHOLE_DAMAGED;
    if (image.has_sha256 && memcmp(found.hash, image.sha256, HASH) != 0) return ISW_WHOLE_DAMAGED;

    // The end of a file need not be a multiple of 4, as `read` wants it. What is left over there is not looked at.
    for (uint32_t at = found.length, end = file_size & ~3u; at < end;) {
        uint32_t length = least(ISW_PIECE, end - at);
        if (!read(context, at, piece, length)) return ISW_WHOLE_UNREADABLE;
        for (uint32_t i = 0; i < length; i++) {
            if (piece[i] != 0xFF) return ISW_WHOLE_MORE;
        }
        at += length;
    }
    *sum = found;
    return ISW_WHOLE;
}

bool isw_whole_same(isw_read_t read, void *context, const isw_sum_t *sum, const isw_hash_t *hash, const uint8_t *first,
                    uint8_t *piece)
{
    uint8_t got[HASH], carried[HASH];
    uint32_t kept = 0;
    hash->begin(hash->context);
    for (uint32_t at = 0; at < sum->length;) {
        uint32_t length = least(ISW_PIECE, sum->length - at);
        const uint8_t *bytes = at == 0 ? first : piece;
        if (at > 0 && !read(context, at, piece, length)) return false;
        uint32_t hashed = at < sum->hashed ? least(length, sum->hashed - at) : 0;
        hash->add(hash->context, bytes, hashed);
        for (uint32_t i = hashed; i < length; i++) carried[kept++] = bytes[i];
        at += length;
    }
    hash->end(hash->context, got);
    return memcmp(got, sum->hash, HASH) == 0 && (kept == 0 || memcmp(carried, sum->hash, HASH) == 0);
}
