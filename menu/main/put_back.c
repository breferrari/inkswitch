#include "put_back.h"

#include <stdio.h>
#include <string.h>

#include "bootloader_common.h"
#include "card.h"
#include "card_back.h"
#include "esp_app_desc.h"
#include "freertos/FreeRTOS.h"
#include "freertos/task.h"
#include "isw_menu.h"
#include "isw_put_back.h"
#include "keys.h"
#include "panel/panel.h"
#include "screen/screen.h"

#define FOLDER "/inkswitch/"

// The firmware in the file, once it was checked.
static struct {
    isw_image_t image;
    isw_identity_t is;
    isw_sum_t sum;
} checked;

const char *put_back_file(void)
{
    static char name[ISW_FILE_NAME_ROOM];
    isw_put_back_file(slots_displaced(), name);
    return name;
}

static card_state_t open_file(uint32_t *size)
{
    char path[sizeof FOLDER + ISW_FILE_NAME_ROOM];
    snprintf(path, sizeof path, FOLDER "%s", put_back_file());
    return card_open(path, size);
}

static bool read_image(int slot)
{
    isw_image_state_t state = isw_image_read(card_read, NULL, slots_partition(slot)->size, &checked.image);
    return (state == ISW_IMAGE_OK || state == ISW_IMAGE_NO_DETAILS) && checked.image.chip == CONFIG_IDF_FIRMWARE_CHIP_ID;
}

put_back_state_t put_back_look(int slot)
{
    uint32_t size;
    if (!put_back_file()[0]) return PUT_BACK_NO_FILE;
    put_back_state_t state = PUT_BACK_NO_FILE;
    if (open_file(&size) == CARD_OPEN) state = read_image(slot) ? PUT_BACK_READY : PUT_BACK_UNFIT;
    card_close();
    return state;
}

// The loader refuses an image for another revision of the chip or of its fuses, and the old one would be gone by then.
static bool for_this_chip(void)
{
    esp_image_header_t header;
    esp_app_desc_t app;
    return card_read(NULL, 0, &header, sizeof header) &&
           card_read(NULL, sizeof header + sizeof(esp_image_segment_header_t), &app, sizeof app) &&
           bootloader_common_check_chip_validity(&header, ESP_IMAGE_APPLICATION) == ESP_OK &&
           bootloader_common_check_efuse_blk_validity(app.min_efuse_blk_rev_full, app.max_efuse_blk_rev_full) == ESP_OK;
}

static bool before_header(void *context) // the slot
{
    const int *slot = context;
    printf("menu: record: name %s\n", slots_label(*slot));
    return slots_name(*slot, &checked.is);
}

// The owner's answer. No key for some minutes is a no.
static bool yes(void)
{
    keys_wait_for_release();
    printf("menu: asked\n");
    for (TickType_t began = xTaskGetTickCount(); pdTICKS_TO_MS(xTaskGetTickCount() - began) < ISW_MENU_LEFT_MS;) {
        isw_key_t key = keys_next();
        if (key == ISW_KEY_NONE) continue;
        keys_wait_for_release();
        return key == ISW_KEY_SELECT;
    }
    return false;
}

static const char *compared(void)
{
    isw_copy_t it = slots_compare(&checked.image);
    printf("menu: the copy is %s\n", it == ISW_COPY_SAME ? "the same" : it == ISW_COPY_ANOTHER ? "another one" : "not to compare");
    switch (it) {
    case ISW_COPY_SAME:
        return "It is the one that was there.";
    case ISW_COPY_ANOTHER:
        return "It is not the one that was there.\nIt may be another version.";
    default:
        return "Whether it is the one that was\nthere cannot be told.";
    }
}

static bool ask(int slot, int last, const slot_text_t text[2])
{
    static char lines[480];
    char own[ISW_FILE_NAME_ROOM], other[80] = "";
    char padded[32];
    memcpy(padded, checked.image.name, sizeof padded);
    isw_put_back_file(padded, own);
    // Another firmware may be in a file of this name. The name inside need not be the owner's, so this is only told.
    if (own[0] && strcmp(own, put_back_file()) != 0 && !slots_is_library(padded)) {
        snprintf(other, sizeof other, "It calls itself:\n  %.32s\n", checked.image.name);
    }
    bool replaces = text[slot].version[0] || strcmp(text[slot].name, "Empty") != 0;
    snprintf(lines, sizeof lines, "The file on the card is\n  %s%.32s\n%s\n%s\n%s\n  %.18s %.14s\n\nThis one stays as it is:\n  %.18s %.14s",
             checked.is.version[0] ? "version " : "without a version", checked.is.version, compared(), other,
             replaces ? "It takes the place of the old copy" : "It goes into the slot that is", replaces ? text[slot].name : "empty",
             text[slot].version, text[last].name, text[last].version);
    char title[40];
    snprintf(title, sizeof title, "Put %.15s back?", checked.is.name);
    // A question that nobody could see has no yes.
    return panel_show(screen_page(title, lines, "Power: yes   Left/Right: no")) && yes();
}

static const char *refusal(isw_whole_t why)
{
    switch (why) {
    case ISW_WHOLE_TOO_LONG:
        return "The file is too long.\nNothing was changed.";
    case ISW_WHOLE_OTHER_CHIP:
        return "The file is for another reader.\nNothing was changed.";
    case ISW_WHOLE_UNREADABLE:
        return "The card could not be read.\nNothing was changed.";
    case ISW_WHOLE_ANOTHER:
        return "The file is another one now.\nNothing was changed.";
    default:
        return "The file on the card is damaged.\nNothing was changed.";
    }
}

static const char *check_ask_write(int slot, int last, const slot_text_t text[2], uint32_t size)
{
    isw_back_t job = card_back(slots_partition(slot), size);
    isw_whole_t why = isw_whole_file(job.read_file, job.file, size, job.slot_size, job.chip, job.hash, job.piece, &checked.sum);
    printf("menu: checked: %d\n", (int)why);
    if (why != ISW_WHOLE) return refusal(why);
    if (!read_image(slot)) return refusal(ISW_WHOLE_UNREADABLE);
    if (!for_this_chip()) return refusal(ISW_WHOLE_OTHER_CHIP);
    slots_identity(card_read, NULL, &checked.image, &checked.is);
    if (!ask(slot, last, text)) return "Nothing was changed.";

    static char lines[200], done[100];
    snprintf(lines, sizeof lines, "%.18s %.14s\n\nDo not switch off the reader.\nThe screen stands still until it is\ndone.", checked.is.name,
             checked.is.version);
    // Without this picture it goes on all the same: the yes was to a question that was shown.
    panel_show(screen_page("Putting it back ...", lines, ""));
    job.wanted = &checked.sum;
    job.before_first = before_header;
    job.context = &slot;
    isw_back_result_t result = isw_back(&job, &why);
    printf("menu: put back: %d\n", (int)result);
    if (result == ISW_BACK_REFUSED) return refusal(why);
    snprintf(done, sizeof done, result == ISW_BACK_DONE ? "%.18s is back." : "%.18s was not put back.\nTry again, or run inkswitch add on a\ncomputer.",
             checked.is.name);
    return done;
}

const char *put_back(int slot, int last, const slot_text_t text[2])
{
    uint32_t size;
    panel_show(screen_page("Checking the file ...", put_back_file(), ""));
    const char *told = open_file(&size) == CARD_OPEN ? check_ask_write(slot, last, text, size) : refusal(ISW_WHOLE_UNREADABLE);
    card_close();
    keys_wait_for_release();
    return told;
}
