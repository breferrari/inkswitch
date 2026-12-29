#pragma once

#include "esp_partition.h"
#include "isw_back.h"

// What isw_back() needs on the reader: the open file on the card, a slot in the flash, SHA-256 and two buffers. There is one of
// each, so it is one job at a time. The caller opens the card and sets what else it wants.
isw_back_t card_back(const esp_partition_t *slot, uint32_t file_size);

// Reading a slot, as isw_read_t has it.
bool card_back_read_slot(void *slot, uint32_t offset, void *out, size_t length);
