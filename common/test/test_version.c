#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "check.h"
#include "isw_undone.h"
#include "isw_version.h"

static uint8_t flash[16384];

static bool read_flash(void *context, uint32_t offset, void *out, size_t len)
{
    (void)context;
    if (offset % 4 || len % 4 || offset + len > sizeof flash) return false;
    memcpy(out, flash + offset, len);
    return true;
}

static char rules[1024];

// Runs every case of testdata/versions.txt. That file says what it holds.
static int run_file(const char *path)
{
    static char line[256];
    char what[80] = "", name[32] = {0}, want[33] = "";
    isw_image_t image = {.length = sizeof flash};
    int cases = 0;
    FILE *file = fopen(path, "r");
    if (!file) return 0;
    for (bool more = true; more;) {
        more = fgets(line, sizeof line, file) != NULL;
        line[more ? strcspn(line, "\n") : 0] = 0;
        bool starts = strncmp(line, "case ", 5) == 0;
        if ((starts || !more) && what[0]) {
            char got[33];
            isw_version_find(read_flash, NULL, &image, rules, name, got);
            CHECK(what, strcmp(got, want) == 0);
            cases++;
        }
        if (starts) {
            snprintf(what, sizeof what, "%.79s", line + 5);
            memset(flash, 0xFF, sizeof flash);
            memset(name, 0, sizeof name);
            image = (isw_image_t){.length = sizeof flash};
            want[0] = 0;
        } else if (strncmp(line, "rule ", 5) == 0) {
            strcat(strcat(rules, line + 5), "\n");
        } else if (strncmp(line, "name ", 5) == 0) {
            memcpy(name, line + 5, strlen(line + 5));
        } else if (strncmp(line, "project ", 8) == 0) {
            strcpy(image.name, line + 8);
        } else if (strncmp(line, "described ", 10) == 0) {
            strcpy(image.version, line + 10);
        } else if (strncmp(line, "want ", 5) == 0) {
            strcpy(want, line + 5);
        } else if (strncmp(line, "at ", 3) == 0) {
            char *text;
            size_t at = strtoul(line + 3, &text, 10);
            char *end = strstr(++text, "\\n");
            if (end) memcpy(end, "\n", 2);
            memcpy(flash + at, text, strlen(text) + 1);
        }
    }
    fclose(file);
    return cases;
}

static void place(size_t at, const char *text)
{
    memset(flash, 0xFF, sizeof flash);
    memcpy(flash + at, text, strlen(text) + 1);
}

int main(void)
{
    CHECK_EQUAL("cases in the file", run_file("testdata/versions.txt"), 17);

    int wrong = 0;
    for (size_t at = 0; at < sizeof flash - 32; at++) { // at every place, the borders of the blocks included
        char padded[32] = "First", got[33];
        isw_image_t image = {.length = sizeof flash};
        place(at, "First version: 2.1.0");
        isw_version_find(read_flash, NULL, &image, rules, padded, got);
        wrong += strcmp(got, "2.1.0") != 0;
    }
    CHECK_EQUAL("wrong at any place in the image", wrong, 0);

    // What the record says of an image.
    place(100, "First version: 2.2.0");
    isw_answer_t a = {.current = 0, .record = {.chosen = 0}};
    strcpy(a.record.slot[0].name, "First");
    strcpy(a.record.slot[0].version, "2.1.0");
    memset(a.record.slot[0].sha256, 1, 32);
    strcpy(a.record.slot[1].name, "Second");
    strcpy(a.record.slot[1].version, "9");
    memset(a.record.slot[1].sha256, 2, 32);
    a.record.otadata_seen[0] = 4; // an update in slot 1 that was told of
    a.record.otadata_seen[1] = ISW_NOT_TOLD;
    isw_answer_t before = a;
    isw_image_t image = {.length = sizeof flash, .has_sha256 = true, .name = "some-builder", .version = "x"};
#define UPDATE(slot) isw_identity_update(read_flash, NULL, &image, rules, &a, slot)
    memset(image.sha256, 2, 32);
    CHECK("an image that is known changes nothing", !UPDATE(1) && !memcmp(&a, &before, sizeof a));
    memset(image.sha256, 3, 32);
    CHECK("a new image changes the record", UPDATE(1));
    CHECK("an update that is undone there is news", a.record.otadata_seen[0] == ISW_NOT_TOLD);
    CHECK("it has the name of the firmware that ran", !strcmp(a.record.slot[1].name, "First"));
    CHECK("and its own version", !strcmp(a.record.slot[1].version, "2.2.0") && a.record.slot[1].sha256[31] == 3);
    CHECK("the firmware that was there is lost", a.record.layout_changed && !strcmp(a.record.displaced, "Second"));
    CHECK("with its hash", a.record.displaced_sha256[0] == 2 && a.record.displaced_sha256[31] == 2);
    CHECK("the other slot stays", !memcmp(&a.record.slot[0], &before.record.slot[0], sizeof a.record.slot[0]));
    CHECK("once", !UPDATE(1));
    place(100, "nothing");
    memset(image.sha256, 4, 32);
    CHECK("no version found: never the old one", UPDATE(1) && !a.record.slot[1].version[0] && !strcmp(a.record.slot[1].name, "First"));
    memset(image.sha256, 1, 32);
    CHECK("a copy of the other slot's image is known", UPDATE(1) && !strcmp(a.record.slot[1].version, "2.1.0"));
    CHECK("the first that was lost is still the one to tell of", !strcmp(a.record.displaced, "Second") && a.record.displaced_sha256[0] == 2);
    a = before;
    strcpy(a.record.slot[1].name, "First");
    a.record.slot[1].version[0] = 0;
    memset(image.sha256, 2, 32);
    place(100, "First version: 2.2.0");
    CHECK("the version alone is new: what was told stays told", UPDATE(1) && a.record.otadata_seen[0] == 4);
    place(100, "nothing");
    a = before;
    memset(image.sha256, 6, 32);
    CHECK("a firmware that is updated in its own slot is not lost", UPDATE(0) && !a.record.layout_changed);
    a = (isw_answer_t){.current = -1};
    memset(image.sha256, 5, 32);
    CHECK("no record, a library's name: no name", UPDATE(0) && !a.record.slot[0].name[0] && !a.record.slot[0].version[0]);
    strcpy(image.name, "own-name");
    CHECK("no record, a name of its own", UPDATE(1) && !strcmp(a.record.slot[1].name, "own-name") && !strcmp(a.record.slot[1].version, "x"));
    // As the installer leaves the record: with the owner's name and the hash, and without a version.
    a = before;
    memset(image.sha256, 7, 32);
    memcpy(a.record.slot[1].sha256, image.sha256, 32);
    memset(a.record.slot[1].version, 0, 32);
    CHECK("the version of a known image is found", UPDATE(1) && !strcmp(a.record.slot[1].version, "x") && !UPDATE(1));
    CHECK("its name stays, and nothing is lost", !strcmp(a.record.slot[1].name, before.record.slot[1].name) && !a.record.layout_changed);
    image.has_sha256 = false;
    memset(image.sha256, 0, 32);
    a = before;
    CHECK("an image without a hash", UPDATE(1) && !UPDATE(1));
    a = before;
    memset(&a.record.slot[1], 0, sizeof a.record.slot[1]);
    strcpy(a.record.slot[1].name, "Given");
    CHECK("an image without a hash keeps the name it was given", UPDATE(1) && !strcmp(a.record.slot[1].name, "Given") && !a.record.layout_changed && !UPDATE(1));
    strcpy(image.version, "y");
    CHECK("and never shows the version of an earlier one", UPDATE(1) && !strcmp(a.record.slot[1].version, "y"));

    char library[32] = "some-builder", other[32] = "Listed";
    CHECK("a library's name is known as one", isw_version_is_library(rules, library));
    CHECK("another name is not", !isw_version_is_library(rules, other));

    return finish("version");
}
