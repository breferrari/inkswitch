#include "isw_image.h"

#include <string.h>

#include "isw_bytes.h"

// ESP-IDF's esp_app_format.h and esp_app_desc.h: the image header, then the segments, each with a header of its own.
// The app description is the beginning of the first segment.
enum {
    IMAGE_HEADER = 24,
    SEGMENT_HEADER = 8,
    MAX_SEGMENTS = 16,
    AT_SEGMENTS = 1,
    AT_CHIP = 12,
    AT_HASH_APPENDED = 23,
    AT_DETAILS = IMAGE_HEADER + SEGMENT_HEADER,
    AT_VERSION = 16, // in the app description
    AT_NAME = 48,
    DETAILS_READ = 80,
    HASH = 32,
};
static const uint8_t image_magic = 0xE9;
static const uint32_t details_magic = 0xABCD5432u;

isw_image_state_t isw_image_read(isw_read_t read, void *context, uint32_t slot_size, isw_image_t *image)
{
    _Alignas(4) uint8_t header[IMAGE_HEADER], segment[SEGMENT_HEADER], details[DETAILS_READ], hash[HASH];
    isw_image_t found = {0};
    memset(image, 0, sizeof *image);

    if (slot_size < IMAGE_HEADER || !read(context, 0, header, sizeof header) || header[0] != image_magic) {
        return ISW_IMAGE_NONE;
    }
    if (header[AT_SEGMENTS] == 0 || header[AT_SEGMENTS] > MAX_SEGMENTS) return ISW_IMAGE_BROKEN;
    found.chip = isw_get16(header + AT_CHIP);

    // `at` never passes slot_size, so no sum below can overflow.
    uint32_t at = IMAGE_HEADER, first = 0;
    for (int i = 0; i < header[AT_SEGMENTS]; i++) {
        if (slot_size - at < SEGMENT_HEADER || !read(context, at, segment, sizeof segment)) return ISW_IMAGE_BROKEN;
        at += SEGMENT_HEADER;
        uint32_t length = isw_get32(segment + 4);
        if (length % 4 != 0 || length > slot_size - at) return ISW_IMAGE_BROKEN;
        at += length;
        if (i == 0) first = length;
    }
    // One byte of checksum ends the last block of 16 bytes. The hash follows.
    uint32_t left = slot_size - at, end = 16 - at % 16;
    found.has_sha256 = header[AT_HASH_APPENDED] != 0; // any other value, as ESP-IDF has it
    if (left < end || (found.has_sha256 && left - end < HASH)) return ISW_IMAGE_BROKEN;
    at += end;
    if (found.has_sha256) {
        if (!read(context, at, hash, HASH)) return ISW_IMAGE_BROKEN;
        memcpy(found.sha256, hash, HASH);
        at += HASH;
    }
    found.length = at;

    bool detailed = false;
    if (first >= DETAILS_READ) {
        if (!read(context, AT_DETAILS, details, sizeof details)) return ISW_IMAGE_BROKEN;
        detailed = isw_get32(details) == details_magic;
    }
    if (detailed) {
        memcpy(found.version, details + AT_VERSION, 32);
        memcpy(found.name, details + AT_NAME, 32);
    }
    *image = found;
    return detailed ? ISW_IMAGE_OK : ISW_IMAGE_NO_DETAILS;
}
