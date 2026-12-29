#pragma once

#include "isw_image.h"
#include "isw_record.h"

// The version to show for the image in a slot. `rules` is the text of profiles/firmwares.txt, which says its format and
// ends with a zero byte. `name` is the name in the record, of up to 32 bytes. `out` is empty if no version is found, and
// never a guess.
void isw_version_find(isw_read_t read, void *context, const isw_image_t *image, const char *rules, const char name[32],
                      char out[33]);

// Whether this name, of up to 32 bytes, is a library's, which says nothing about the firmware.
bool isw_version_is_library(const char *rules, const char name[32]);

// Brings what `answer` says of a slot in line with the image in it. True if that changed the record in `answer`.
// An image that the record knows keeps its name, and gets its version if the record has none yet.
// An image that the record does not know was written by the firmware that ran before, as its own update, so it gets that
// one's name. Of two images without a hash one cannot tell which is which: then the name in the record stays. The name and
// the hash that were there are kept as those of the displaced firmware, if no slot has that name now. Without a record it gets the name in its app description, or none if that is a library's.
bool isw_identity_update(isw_read_t read, void *context, const isw_image_t *image, const char *rules,
                         isw_answer_t *answer, int slot);
