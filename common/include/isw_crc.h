#pragma once

#include <stddef.h>
#include <stdint.h>

// CRC-32 as zlib and the ESP-IDF ROM compute it: polynomial 0xEDB88320, initial value and final XOR 0xFFFFFFFF.
uint32_t isw_crc32(const unsigned char *data, size_t len);
