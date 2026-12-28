#include "card_trial.h"

#include <inttypes.h>
#include <stdio.h>
#include <string.h>

#include "card.h"
#include "esp_partition.h"
#include "isw_back.h"
#include "mbedtls/sha256.h"

static bool spoil, erased;

static bool read_file(void *context, uint32_t offset, void *out, size_t length)
{
    if (!card_read(context, offset, out, length)) return false;
    if (spoil && erased && offset == 2 * ISW_PIECE) ((uint8_t *)out)[0] ^= 1;
    return true;
}

static bool read_slot(void *slot, uint32_t offset, void *out, size_t length)
{
    return esp_partition_read(slot, offset, out, length) == ESP_OK;
}

static bool erase(void *slot, uint32_t offset, uint32_t length)
{
    printf("menu: erase %" PRIu32 " %" PRIu32 "\n", offset, length);
    erased = true;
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

void card_trial(void)
{
    static const char *const states[] = {"open", "no card", "not readable", "no such file"};
    static const char *const results[] = {"done", "refused", "not readable", "not erased", "not written", "not the same"};
    static const char *const whys[] = {"", ", no firmware", ", damaged", ", for another chip", ", too long",
                                       ", something behind it", ", not readable"};
    static _Alignas(4) uint8_t first[ISW_PIECE], piece[ISW_PIECE];
    static mbedtls_sha256_context sha;
    const isw_hash_t hash = {hash_begin, hash_add, hash_end, &sha};

    char order[128] = {0};
    const esp_partition_t *orders =
        esp_partition_find_first(ESP_PARTITION_TYPE_DATA, ESP_PARTITION_SUBTYPE_DATA_COREDUMP, NULL);
    if (!orders || esp_partition_read(orders, TRIAL_ORDER, order, sizeof order - 1) != ESP_OK) return;
    char *rest, *word = strtok_r(order, " ", &rest), *number = strtok_r(NULL, " ", &rest);
    const char *path = strtok_r(NULL, " ", &rest), *more = strtok_r(NULL, " ", &rest);
    if (!word || strcmp(word, "back") != 0 || !number || !path) return;
    spoil = more && strcmp(more, "spoil") == 0;

    const esp_partition_t *slot =
        esp_partition_find_first(ESP_PARTITION_TYPE_APP, ESP_PARTITION_SUBTYPE_APP_OTA_0 + (number[0] == '1'), NULL);
    isw_back_t job = {.read_file = read_file, .read_slot = read_slot, .erase = erase, .write = write, .slot = (void *)slot,
                      .slot_size = slot->size, .chip = CONFIG_IDF_FIRMWARE_CHIP_ID, .hash = &hash, .first = first,
                      .piece = piece};
    card_state_t state = card_open(path, &job.file_size);
    printf("menu: card: %s\n", states[state]);
    if (state == CARD_OPEN) {
        isw_whole_t why;
        isw_back_result_t result = isw_back(&job, &why);
        printf("menu: back: %s%s\n", results[result], whys[why]);
    }
    card_close();
}
