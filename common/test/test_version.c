#include <stdio.h>
#include <string.h>

#include "isw_version.h"

static int failed, count;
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
    isw_version_find(read_flash, NULL, &image, rules, sizeof rules - 1, padded, got);
    count++;
    if (strcmp(got, want)) {
        failed++;
        printf("FAIL %s: got \"%s\", want \"%s\"\n", what, got, want);
    }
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
        isw_version_find(read_flash, NULL, &image, rules, sizeof rules - 1, padded, got);
        wrong += strcmp(got, "2.1.0") != 0;
    }
    count++;
    if (wrong) {
        failed++;
        printf("FAIL at any place in the image: %d wrong\n", wrong);
    }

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
    isw_answer_t before = a;
    isw_image_t image = {.length = sizeof flash, .has_sha256 = true, .name = "some-builder", .version = "x"};
#define UPDATE(slot) isw_identity_update(read_flash, NULL, &image, rules, sizeof rules - 1, &a, slot)
#define EXPECT(what, is) do { count++; if (!(is)) { failed++; printf("FAIL %s\n", what); } } while (0)
    memset(image.sha256, 2, 32);
    EXPECT("an image that is known changes nothing", !UPDATE(1) && !memcmp(&a, &before, sizeof a));
    memset(image.sha256, 3, 32);
    EXPECT("a new image changes the record", UPDATE(1));
    EXPECT("it has the name of the firmware that ran", !strcmp(a.record.slot[1].name, "First"));
    EXPECT("and its own version", !strcmp(a.record.slot[1].version, "2.2.0") && a.record.slot[1].sha256[31] == 3);
    EXPECT("the other slot stays", !memcmp(&a.record.slot[0], &before.record.slot[0], sizeof a.record.slot[0]));
    EXPECT("once", !UPDATE(1));
    place(100, "nothing");
    memset(image.sha256, 4, 32);
    EXPECT("no version found: never the old one", UPDATE(1) && !a.record.slot[1].version[0] && !strcmp(a.record.slot[1].name, "First"));
    memset(image.sha256, 1, 32);
    EXPECT("a copy of the other slot's image is known", UPDATE(1) && !strcmp(a.record.slot[1].version, "2.1.0"));
    a = (isw_answer_t){.current = -1};
    memset(image.sha256, 5, 32);
    EXPECT("no record, a library's name: no name", UPDATE(0) && !a.record.slot[0].name[0] && !a.record.slot[0].version[0]);
    strcpy(image.name, "own-name");
    EXPECT("no record, a name of its own", UPDATE(1) && !strcmp(a.record.slot[1].name, "own-name") && !strcmp(a.record.slot[1].version, "x"));
    image.has_sha256 = false;
    memset(image.sha256, 0, 32);
    a = before;
    EXPECT("an image without a hash", UPDATE(1) && !UPDATE(1));

    if (failed) return 1;
    printf("version: %d checks passed\n", count);
    return 0;
}
