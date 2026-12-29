// When a firmware that was overwritten may be put back, what the record says after a cut at each write, and the file's name.
#include <stdlib.h>
#include <string.h>

#include "check.h"
#include "isw_put_back.h"
#include "isw_version.h"

static isw_record_t record_of(const char *first, const char *second, const char *missing)
{
    isw_record_t r = {.chosen = 1, .layout_changed = missing[0] != 0};
    strcpy(r.slot[0].name, first);
    strcpy(r.slot[1].name, second);
    strcpy(r.displaced, missing);
    return r;
}

static const isw_put_back_t good = {.ours = true, .usable = {true, true}, .last = 1};

static void names(void)
{
    static char line[256];
    int cases = 0;
    FILE *f = fopen("testdata/file-names.txt", "r");
    while (f && fgets(line, sizeof line, f)) {
        if (line[0] == '#') continue;
        char *from = strchr(line, '"') + 1, *end = strchr(from, '"'), *to = strchr(end + 1, '"') + 1;
        *end = *strchr(to, '"') = 0;
        char name[32] = {0}, out[ISW_FILE_NAME_ROOM];
        memcpy(name, from, strlen(from));
        memset(out, 'x', sizeof out);
        isw_put_back_file(name, out);
        CHECK(from, strcmp(out, to) == 0);
        cases++;
    }
    if (f) fclose(f);
    CHECK("the file has cases", cases >= 14);
}

int main(void)
{
    // The second slot updated itself over "Other", which was in it, and left "Mine" in the first.
    isw_record_t r = record_of("Mine", "Mine", "Other");
    CHECK_EQUAL("into the slot that the update left", isw_put_back_slot(&r, &good), 0);
    isw_put_back_t now = good;
    now.last = 0;
    CHECK_EQUAL("the same the other way round", isw_put_back_slot(&r, &now), 1);
    now = good, now.on_trial = true;
    CHECK_EQUAL("not while the loader may go back to that slot", isw_put_back_slot(&r, &now), -1);
    now = good, now.ours = false;
    CHECK_EQUAL("not without a record of ours", isw_put_back_slot(&r, &now), -1);
    now = good, now.fails = true;
    CHECK_EQUAL("not while the one that starts fails", isw_put_back_slot(&r, &now), -1);
    now = good, now.last = -1;
    CHECK_EQUAL("not if nothing is chosen", isw_put_back_slot(&r, &now), -1);
    now = good, now.usable[1] = false;
    CHECK_EQUAL("not if the one that starts is gone", isw_put_back_slot(&r, &now), -1);
    r = record_of("Mine", "Mine", "");
    CHECK_EQUAL("not if nothing is missing", isw_put_back_slot(&r, &good), -1);
    r = record_of("Third", "Mine", "Other");
    CHECK_EQUAL("not over another firmware", isw_put_back_slot(&r, &good), -1);
    now = good, now.usable[0] = false;
    CHECK_EQUAL("over a damaged one, or none", isw_put_back_slot(&r, &now), 0);
    r = record_of("", "", "Other");
    CHECK_EQUAL("not over one without a name", isw_put_back_slot(&r, &good), -1);

    // What an opening finds after each write.
    isw_identity_t is = {.name = "Other", .version = "2", .sha256 = {7}};
    r = record_of("Mine", "Mine", "Other");
    r.slot[0].sha256[0] = 1, r.slot[1].sha256[0] = 2;
    CHECK_EQUAL("not begun", isw_put_back_begun(&r), -1);
    isw_put_back_name(&r, 0, &is);
    CHECK_EQUAL("begun", isw_put_back_begun(&r), 0);
    CHECK("it is still missing", r.layout_changed && strcmp(r.displaced, "Other") == 0);
    now = good, now.usable[0] = false;
    CHECK_EQUAL("a slot without a header, or with a damaged image: offered again", isw_put_back_slot(&r, &now), 0);
    isw_answer_t answer = {.found = ISW_FOUND, .record = r};
    isw_image_t image = {.has_sha256 = true, .sha256 = {7}};
    CHECK("the image has its own name", !isw_identity_update(NULL, NULL, &image, "", &answer, 0) &&
                                            strcmp(answer.record.slot[0].name, "Other") == 0);
    CHECK_EQUAL("a record from before the hash was kept", isw_put_back_compare(&r, &image), ISW_COPY_UNKNOWN);
    r.displaced_sha256[0] = 7;
    CHECK_EQUAL("the file is the one that was there", isw_put_back_compare(&r, &image), ISW_COPY_SAME);
    r.displaced_sha256[31] = 1;
    CHECK_EQUAL("another one, by its last byte", isw_put_back_compare(&r, &image), ISW_COPY_ANOTHER);
    image.has_sha256 = false;
    CHECK_EQUAL("a file without a hash", isw_put_back_compare(&r, &image), ISW_COPY_UNKNOWN);
    isw_put_back_done(&r);
    CHECK("then nothing is missing", !r.layout_changed && !r.displaced[0] && !r.displaced_sha256[0] && !r.displaced_sha256[31] && isw_put_back_begun(&r) == -1);
    CHECK_EQUAL("and it is not offered", isw_put_back_slot(&r, &good), -1);
    CHECK("the names stay", strcmp(r.slot[0].name, "Other") == 0 && strcmp(r.slot[1].name, "Mine") == 0);
    names();
    return finish("put back");
}
