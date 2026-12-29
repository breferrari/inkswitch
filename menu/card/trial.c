#include "card_trial.h"

#include <stdio.h>
#include <string.h>

#include "card.h"
#include "esp_partition.h"
#include "card_back.h"

static bool spoil, erased;
static isw_back_t job;

static bool read_file(void *context, uint32_t offset, void *out, size_t length)
{
    if (!card_read(context, offset, out, length)) return false;
    if (spoil && erased && offset == 2 * ISW_PIECE) ((uint8_t *)out)[0] ^= 1;
    return true;
}

static bool erase(void *slot, uint32_t offset, uint32_t length)
{
    erased = true;
    return job.erase(slot, offset, length);
}

void card_trial(void)
{
    static const char *const states[] = {"open", "no card", "not readable", "no such file"};
    static const char *const results[] = {"done", "refused", "not readable", "not erased", "not written", "not the same"};
    static const char *const whys[] = {"", ", no firmware", ", damaged", ", for another chip", ", too long",
                                       ", something behind it", ", not readable", ", another one"};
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
    if (!slot) return;
    uint32_t size = 0;
    card_state_t state = card_open(path, &size);
    job = card_back(slot, size);
    printf("menu: card: %s\n", states[state]);
    if (state == CARD_OPEN) {
        isw_whole_t why;
        isw_back_t spoiled = job;
        spoiled.read_file = read_file;
        spoiled.erase = erase;
        isw_back_result_t result = isw_back(&spoiled, &why);
        printf("menu: back: %s%s\n", results[result], whys[why]);
    }
    card_close();
}
