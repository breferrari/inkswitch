#pragma once

#include <stdint.h>

// Little-endian numbers in bytes, wherever they stand.
static inline uint16_t isw_get16(const uint8_t *at)
{
    return (uint16_t)(at[0] | at[1] << 8);
}

static inline uint32_t isw_get32(const uint8_t *at)
{
    return isw_get16(at) | (uint32_t)isw_get16(at + 2) << 16;
}
