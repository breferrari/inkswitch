#include "card_back.h"

#include <inttypes.h>
#include <stdio.h>

#include "card.h"
#include "mbedtls/sha256.h"
#include "sdkconfig.h"

bool card_back_read_slot(void *slot, uint32_t offset, void *out, size_t length)
{
    return esp_partition_read(slot, offset, out, length) == ESP_OK;
}

static bool erase(void *slot, uint32_t offset, uint32_t length)
{
    printf("menu: erase %" PRIu32 " %" PRIu32 "\n", offset, length);
    return esp_partition_erase_range(slot, offset, length) == ESP_OK;
}

static bool write(void *slot, uint32_t offset, const void *bytes, uint32_t length)
{
    printf("menu: write %" PRIu32 " %" PRIu32 "\n", offset, length);
    return esp_partition_write(slot, offset, bytes, length) == ESP_OK;
}

static void hash_begin(void *context)
{
    mbedtls_sha256_init(context);
    mbedtls_sha256_starts(context, 0);
}

static void hash_add(void *context, const void *bytes, size_t length)
{
    mbedtls_sha256_update(context, bytes, length);
}

static void hash_end(void *context, uint8_t out[32])
{
    mbedtls_sha256_finish(context, out);
    mbedtls_sha256_free(context);
}

isw_back_t card_back(const esp_partition_t *slot, uint32_t file_size)
{
    static _Alignas(4) uint8_t first[ISW_PIECE], piece[ISW_PIECE];
    static mbedtls_sha256_context sha;
    static const isw_hash_t hash = {hash_begin, hash_add, hash_end, &sha};
    return (isw_back_t){.read_file = card_read, .file_size = file_size, .read_slot = card_back_read_slot, .erase = erase,
                        .write = write, .slot = (void *)slot, .slot_size = slot->size, .chip = CONFIG_IDF_FIRMWARE_CHIP_ID,
                        .hash = &hash, .first = first, .piece = piece};
}
