// The check of a file, on the cases of testdata/whole.txt, and the order in which a slot is written, cut at each step.
#include <stdlib.h>

#include "check.h"
#include "isw_back.h"
#include "isw_bytes.h"
#include "sha256.h"

#define SLOT (4 * ISW_BLOCK)
#define ROOM (2 * SLOT)
#define CHIP 9

static uint8_t file[ROOM], flash[SLOT], before[SLOT];
static _Alignas(4) uint8_t first[ISW_PIECE], piece[ISW_PIECE];

// What happens to the reads and the writes. A step is one erase or one write.
static struct {
    int step, cut_at;       // the step in which the power goes away, or -1. Half of it is done
    int fails_at;           // the step that says it failed, or -1
    int flips_at;           // the step that writes one wrong bit and says nothing, or -1
    bool flips_last;        // in its last byte, and not in its middle
    uint32_t unreadable;    // reading the file fails from here on
    bool changes;           // the file has another byte once something was erased
    const isw_sum_t *wanted;
    int told_at;            // the step before which the caller was told that the first piece comes, or -1
    bool refuses;           // the caller says no then
    bool off, badly_asked;
} world;

static bool read_file(void *context, uint32_t at, void *out, size_t length)
{
    uint32_t size = *(uint32_t *)context;
    if (at % 4 || length % 4 || at > size || length > size - at) world.badly_asked = true;
    if (at + length > world.unreadable) return false;
    memcpy(out, file + at, length);
    if (world.changes && world.step && at <= 9000 && 9000 < at + length) ((uint8_t *)out)[9000 - at] ^= 1;
    return true;
}

static bool read_slot(void *context, uint32_t at, void *out, size_t length)
{
    (void)context;
    if (at > SLOT || length > SLOT - at) world.badly_asked = true;
    memcpy(out, flash + at, length);
    return !world.off;
}

static bool erase(void *context, uint32_t at, uint32_t length)
{
    (void)context;
    if (at % ISW_PIECE || length % ISW_PIECE || at > SLOT || length > SLOT - at) world.badly_asked = true;
    int step = world.step++;
    if (world.off || step == world.fails_at) return false;
    if (step == world.cut_at) length /= 2, world.off = true;
    memset(flash + at, 0xFF, length);
    return !world.off;
}

static bool write(void *context, uint32_t at, const void *bytes, uint32_t length)
{
    (void)context;
    if (at % 4 || length % 4 || at > SLOT || length > SLOT - at) world.badly_asked = true;
    int step = world.step++;
    if (world.off || step == world.fails_at) return false;
    if (step == world.cut_at) length /= 2, world.off = true;
    for (uint32_t i = 0; i < length; i++) flash[at + i] &= ((const uint8_t *)bytes)[i]; // a write only clears bits
    if (step == world.flips_at) flash[at + (world.flips_last ? length - 1 : length / 2)] ^= 1;
    return !world.off;
}

static bool told(void *context)
{
    (void)context;
    world.told_at = world.step;
    return !world.refuses;
}

static isw_back_result_t back(uint32_t size, isw_whole_t *why)
{
    isw_back_t job = {.read_file = read_file, .file = &size, .file_size = size, .read_slot = read_slot, .erase = erase,
                      .write = write, .slot = NULL, .slot_size = SLOT, .chip = CHIP, .hash = &sha256,
                      .first = first, .piece = piece, .wanted = world.wanted, .before_first = told};
    return isw_back(&job, why);
}

static void good_world(void)
{
    memset(&world, 0, sizeof world);
    world.cut_at = world.fails_at = world.flips_at = world.told_at = -1;
    world.unreadable = UINT32_MAX;
}

typedef struct {
    int hash_byte, chip;
    bool hash_right, no_hash, checksum_right, fills_slot, starts;
} made_t;

// An image of two segments. Its length.
static uint32_t make(uint8_t *to, const made_t *is, uint32_t data)
{
    if (is->fills_slot) data = SLOT - 24 - 8 - 40 - 8 - 4;
    memset(to, 0, 24);
    to[0] = 0xE9;
    to[1] = 2;
    isw_put16(to + 12, (uint16_t)is->chip);
    to[23] = (uint8_t)is->hash_byte;
    uint32_t at = 24, lengths[2] = {40, data};
    uint8_t sum = 0xEF;
    for (int s = 0; s < 2; s++) {
        isw_put32(to + at, 0);
        isw_put32(to + at + 4, lengths[s]);
        at += 8;
        for (uint32_t i = 0; i < lengths[s]; i++) sum ^= to[at + i] = (uint8_t)(i * 7 + (i >> 8) + (uint32_t)s);
        at += lengths[s];
    }
    do to[at++] = 0; while (at % 16);
    to[at - 1] = sum ^ !is->checksum_right;
    if (is->no_hash) return at;
    sha256_begin(&sha256_state);
    sha256_add(&sha256_state, to, at);
    sha256_end(&sha256_state, to + at);
    to[at] ^= !is->hash_right;
    return at + 32;
}

static const made_t good = {.hash_byte = 1, .chip = CHIP, .hash_right = true, .checksum_right = true};

static void run_case(const char *name, const made_t *is)
{
    good_world();
    memset(file, 0xFF, sizeof file);
    for (uint32_t i = 0; i < SLOT; i++) flash[i] = before[i] = (uint8_t)(i * 3);
    uint32_t size = make(file, is, 30000);
    isw_whole_t why;
    isw_back_result_t got = back(size, &why);
    CHECK(name, (got == ISW_BACK_DONE) == is->starts && (why == ISW_WHOLE) == is->starts && !world.badly_asked);
    CHECK(name, is->starts ? memcmp(flash, file, size) == 0 : memcmp(flash, before, SLOT) == 0 && world.step == 0);
}

static int run_file(const char *path)
{
    static char line[256], name[80], word[80];
    made_t is = {0};
    int cases = 0;
    FILE *f = fopen(path, "r");
    if (!f) return 0;
    while (true) {
        bool more = fgets(line, sizeof line, f) != NULL;
        if (!more || sscanf(line, "case %79s", word) == 1) {
            if (cases) run_case(name, &is);
            if (!more) break;
            is = (made_t){0};
            strcpy(name, word);
            cases++;
        } else if (line[0] == '#' || line[0] == '\n') {
            continue;
        } else if (sscanf(line, "hash-byte %d", &is.hash_byte) == 1 || sscanf(line, "chip %d", &is.chip) == 1) {
            continue;
        } else if (sscanf(line, "hash %79s", word) == 1) {
            is.hash_right = strcmp(word, "right") == 0;
            is.no_hash = strcmp(word, "none") == 0;
        } else if (sscanf(line, "checksum %79s", word) == 1) {
            is.checksum_right = strcmp(word, "right") == 0;
        } else if (sscanf(line, "length %79s", word) == 1) {
            is.fills_slot = strcmp(word, "slot") == 0;
        } else if (sscanf(line, "starts %79s", word) == 1) {
            is.starts = strcmp(word, "yes") == 0;
        } else {
            printf("%s: a line that nobody understands: %s", path, line);
            abort();
        }
    }
    fclose(f);
    return cases;
}

// Whether the slot holds the whole file, or nothing that the loader or the menu takes for an image.
static bool whole(uint32_t size)
{
    return memcmp(flash, file, size) == 0;
}

static bool empty(void)
{
    isw_image_t image;
    return isw_image_read(read_slot, NULL, SLOT, &image) == ISW_IMAGE_NONE;
}

// What the loader asks for: it does not start an image that is damaged.
static bool refused_by_loader(void)
{
    isw_sum_t sum;
    world.off = false;
    return isw_whole_file(read_slot, NULL, SLOT, SLOT, CHIP, &sha256, piece, &sum) == ISW_WHOLE_DAMAGED;
}

static void refuse(const char *name, uint32_t size, isw_whole_t want)
{
    isw_whole_t why;
    memcpy(flash, before, SLOT);
    isw_back_result_t got = back(size, &why);
    CHECK(name, got == ISW_BACK_REFUSED && world.step == 0 && memcmp(flash, before, SLOT) == 0 && !world.badly_asked);
    CHECK_EQUAL(name, why, want);
}

int main(void)
{
    uint8_t got[32];
    static const uint8_t abc[4] = {0xba, 0x78, 0x16, 0xbf};
    sha256_begin(&sha256_state);
    sha256_add(&sha256_state, "abc", 3);
    sha256_end(&sha256_state, got);
    CHECK("the hash of these tests is SHA-256", memcmp(got, abc, 4) == 0);

    int cases = run_file("testdata/whole.txt");
    CHECK("the file has cases", cases >= 10);

    // The slot holds another firmware before, which is longer.
    isw_whole_t why;
    memset(before, 0xFF, SLOT);
    make(before, &good, 200000);
    memset(file, 0xFF, sizeof file);
    uint32_t size = make(file, &good, 100000);
    good_world();
    memcpy(flash, before, SLOT);
    CHECK("it is written", back(size, &why) == ISW_BACK_DONE && whole(size));
    CHECK("nothing behind its last block is erased", memcmp(flash + 2 * ISW_BLOCK, before + 2 * ISW_BLOCK, 2 * ISW_BLOCK) == 0);
    int steps = world.step;
    CHECK_EQUAL("two blocks and 25 pieces", steps, 27);
    CHECK_EQUAL("the caller is told before the last one", world.told_at, steps - 1);
    good_world();
    world.refuses = true;
    CHECK("and can stop it", back(size, &why) == ISW_BACK_NOT_WRITTEN && empty() && world.step == steps - 1);

    bool safe = true, repaired = true;
    for (int cut = 0; cut < steps; cut++) {
        good_world();
        memcpy(flash, before, SLOT);
        world.cut_at = cut;
        if (back(size, &why) == ISW_BACK_DONE) safe = false;
        bool last = cut == steps - 1;
        if (last ? !refused_by_loader() : !empty()) safe = false;
        good_world();
        if (back(size, &why) != ISW_BACK_DONE || !whole(size)) repaired = false;
    }
    CHECK("no cut leaves a slot that looks whole", safe);
    CHECK("a second run finishes after each cut", repaired);

    bool named = true, clean = true;
    for (int step = 0; step < steps; step++) {
        for (int kind = 0; kind < 3; kind++) {
            bool erases = step < 2;
            if (kind > 0 && erases) continue;
            good_world();
            memcpy(flash, before, SLOT);
            *(kind ? &world.flips_at : &world.fails_at) = step;
            world.flips_last = kind == 2;
            isw_back_result_t want = kind ? ISW_BACK_NOT_SAME : erases ? ISW_BACK_NOT_ERASED : ISW_BACK_NOT_WRITTEN;
            if (back(size, &why) != want) named = false;
            // If the first block cannot be erased, the firmware from before is still there.
            if (step == 0 ? memcmp(flash, before, SLOT) != 0 : !empty()) clean = false;
        }
    }
    CHECK("each step that fails is named, and so is each wrong bit", named);
    CHECK("the slot is empty after them", clean);

    good_world();
    world.changes = true;
    CHECK("a card that gives another byte the second time", back(size, &why) == ISW_BACK_NOT_SAME && empty());

    good_world();
    refuse("an empty file", 0, ISW_WHOLE_NO_FIRMWARE);
    refuse("a file that is cut short", size - 16, ISW_WHOLE_DAMAGED);
    refuse("one that ends in its header", 20, ISW_WHOLE_NO_FIRMWARE);
    world.unreadable = 50000;
    refuse("a card that cannot be read in the middle", size, ISW_WHOLE_UNREADABLE);
    world.unreadable = 0;
    refuse("a card that cannot be read at all", size, ISW_WHOLE_UNREADABLE);
    good_world();
    file[60000] ^= 1;
    refuse("one bit is wrong", size, ISW_WHOLE_DAMAGED);
    file[60000] ^= 1;
    file[size + 8000] = 0;
    refuse("something is behind it", size + 9000, ISW_WHOLE_MORE);
    file[size + 8000] = 0xFF;
    isw_sum_t wanted;
    CHECK("the sum of the file", isw_whole_file(read_file, &size, size, SLOT, CHIP, &sha256, piece, &wanted) == ISW_WHOLE);
    world.wanted = &wanted;
    CHECK("the one that is wanted", back(size, &why) == ISW_BACK_DONE);
    good_world();
    wanted.hash[31] ^= 1;
    world.wanted = &wanted;
    refuse("a whole one that is not wanted", size, ISW_WHOLE_ANOTHER);
    good_world();
    CHECK("0xFF behind it is nothing", back(size + 9001, &why) == ISW_BACK_DONE && whole(size));
    good_world();
    size = make(file, &good, SLOT);
    refuse("longer than its slot", size, ISW_WHOLE_TOO_LONG);
    file[12] = 5;
    refuse("for another chip", size, ISW_WHOLE_OTHER_CHIP);
    return finish("back");
}
