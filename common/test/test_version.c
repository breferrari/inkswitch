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

static const char rules[] = "# version \"Commented\" \"mark \"\n"
                            "library \"some-builder\"\n"
                            "version \"First\" \"First version: \"\n"
                            "version \"Broken\" \"no end\n"
                            "version \"Last\" \"last=\"";

static void check(const char *what, const char *name, const char *project, const char *described, const char *want)
{
    char padded[32] = {0}, got[33];
    memcpy(padded, name, strlen(name));
    isw_image_t image = {.length = sizeof flash};
    strcpy(image.name, project);
    strcpy(image.version, described);
    isw_version_find(read_flash, NULL, &image, rules, padded, got);
    CHECK(what, strcmp(got, want) == 0);
}

static void place(size_t at, const char *text)
{
    memset(flash, 0xFF, sizeof flash);
    memcpy(flash + at, text, strlen(text) + 1);
}

int main(void)
{
    place(100, "First version: 2.1.0");
    check("the rule of the name", "First", "some-builder", "ee57070", "2.1.0");
    check("the rule goes before the app description", "First", "first", "9.9", "2.1.0");
    check("a name without a rule, and a library builder", "Fork", "some-builder", "ee57070", "");
    check("a name without a rule, and an app description", "Fork", "fork", "0.3.1", "0.3.1");
    check("no app description", "Fork", "", "", "");
    check("a longer name is another one", "First 2", "some-builder", "1", "");
    check("a rule in a comment", "Commented", "some-builder", "1", "");
    check("a rule that is cut off", "Broken", "own", "3", "3");

    int wrong = 0;
    for (size_t at = 0; at < sizeof flash - 32; at++) { // at every place, the borders of the blocks included
        char padded[32] = "First", got[33];
        isw_image_t image = {.length = sizeof flash};
        place(at, "First version: 2.1.0");
        isw_version_find(read_flash, NULL, &image, rules, padded, got);
        wrong += strcmp(got, "2.1.0") != 0;
    }
    CHECK_EQUAL("wrong at any place in the image", wrong, 0);

    place(8, "First version: %s\n");
    memcpy(flash + 9000, "First version: v3.0-rc1 x", 26);
    check("a format text is passed over", "First", "some-builder", "1", "v3.0-rc1");
    place(8, "First version: 1234567890123456789012345678901234567890");
    check("a text longer than a version", "First", "some-builder", "1", "");
    place(sizeof flash - 8, "last=12");
    check("the last line of the rules, at the end of the image", "Last", "some-builder", "1", "12");
    place(8, "nothing");
    check("a rule that finds nothing gives nothing", "First", "own", "7.7", "");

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
