// Runs every case of testdata/images.txt and testdata/tables.txt. Those files say what they hold.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "isw_image.h"
#include "isw_table.h"

static int failed, ran;

static void result(const char *name, bool ok)
{
    ran++;
    if (!ok) {
        failed++;
        printf("FAIL %s\n", name);
    }
}

// An image is mostly bytes that nobody reads, so it is kept in pieces.
typedef struct {
    struct { uint32_t offset; size_t len; uint8_t bytes[320]; } piece[24];
    int pieces, calls;
    uint32_t slot, readable;
    bool badly_asked;
} sparse_t;

static bool read_sparse(void *context, uint32_t offset, void *out, size_t len)
{
    sparse_t *s = context;
    s->calls++;
    if (offset % 4 != 0 || len % 4 != 0 || (uintptr_t)out % 4 != 0 || offset > s->slot || len > s->slot - offset) {
        s->badly_asked = true;
    }
    if (offset > s->readable || len > s->readable - offset) return false;
    memset(out, 0xFF, len);
    for (int i = 0; i < s->pieces; i++) {
        for (size_t b = 0; b < s->piece[i].len; b++) {
            uint32_t at = s->piece[i].offset + (uint32_t)b;
            if (at >= offset && at - offset < len) ((uint8_t *)out)[at - offset] = s->piece[i].bytes[b];
        }
    }
    return true;
}

static size_t unhex(const char *hex, uint8_t *out, size_t room)
{
    size_t n = 0;
    unsigned byte;
    while (sscanf(hex + 2 * n, "%2x", &byte) == 1) {
        if (n == room) abort();
        out[n++] = (uint8_t)byte;
    }
    return n;
}

static int one_of(const char *word, const char *const *words)
{
    for (int i = 0; words[i]; i++) {
        if (strcmp(word, words[i]) == 0) return i;
    }
    printf("unknown state %s\n", word);
    abort();
}

typedef struct {
    char name[80];
    // of an image
    sparse_t image;
    isw_image_state_t image_state;
    isw_image_t want;
    // of a table
    uint8_t bytes[ISW_TABLE_BYTES];
    size_t size;
    uint32_t flash;
    isw_table_state_t table_state;
    isw_table_t table;
} case_t;

static void run_image(case_t *c)
{
    isw_image_t got;
    c->image.readable = c->image.slot;
    isw_image_state_t state = isw_image_read(read_sparse, &c->image, c->image.slot, &got);
    result(c->name, state == c->image_state && got.chip == c->want.chip && got.length == c->want.length &&
                        got.has_sha256 == c->want.has_sha256 && memcmp(got.sha256, c->want.sha256, 32) == 0 &&
                        strcmp(got.name, c->want.name) == 0 && strcmp(got.version, c->want.version) == 0 &&
                        !c->image.badly_asked && c->image.calls <= 19);

    // Cut anywhere before its end, it is never taken for a whole one.
    bool refused = true;
    for (uint32_t n = 0; c->want.length && n < c->want.length; n += n < 400 ? 1 : 4093) {
        c->image.readable = n;
        state = isw_image_read(read_sparse, &c->image, c->image.slot, &got);
        if (c->want.has_sha256 && (state == ISW_IMAGE_OK || state == ISW_IMAGE_NO_DETAILS || got.length)) refused = false;
        state = isw_image_read(read_sparse, &c->image, n, &got);
        if (state == ISW_IMAGE_OK || state == ISW_IMAGE_NO_DETAILS || got.length) refused = false;
    }
    result(c->name, refused && !c->image.badly_asked);
}

static void run_table(case_t *c)
{
    static isw_table_t got;
    bool ok = isw_table_read(c->bytes, c->size, c->flash, &got) == c->table_state && got.count == c->table.count;
    for (int i = 0; ok && i < got.count; i++) {
        const isw_partition_t *g = &got.entry[i], *w = &c->table.entry[i];
        ok = g->type == w->type && g->subtype == w->subtype && g->offset == w->offset && g->size == w->size &&
             strcmp(g->label, w->label) == 0 && isw_table_find(&got, w->type, w->subtype) == g;
    }
    result(c->name, ok && isw_table_find(&got, 0x77, 0x77) == NULL);
}

static int run_file(const char *path, void (*run)(case_t *))
{
    static const char *const image_states[] = {"none", "broken", "no-details", "ok", NULL};
    static const char *const table_states[] = {"ok", "empty", "damaged", "outside", "overlap", NULL};
    static char line[1024], word[80], text[80];
    static case_t c;
    int cases = 0;
    unsigned offset, a[4];
    FILE *f = fopen(path, "r");
    if (!f) return 0;
    while (true) {
        bool more = fgets(line, sizeof line, f) != NULL;
        if (!more || sscanf(line, "case %79s", word) == 1) {
            if (cases) run(&c);
            if (!more) break;
            memset(&c, 0, sizeof c);
            strcpy(c.name, word);
            cases++;
        } else if (line[0] == '#' || line[0] == '\n') {
            continue;
        } else if (line[0] == '@' && run == run_table) {
            c.size += unhex(line + 1, c.bytes + c.size, sizeof c.bytes - c.size);
        } else if (sscanf(line, "@%u %79s", &offset, word) == 2) {
            if (c.image.pieces == 24) abort();
            int i = c.image.pieces++;
            c.image.piece[i].offset = offset;
            c.image.piece[i].len = unhex(strchr(line, ' ') + 1, c.image.piece[i].bytes, 320);
        } else if (sscanf(line, "state %79s", word) == 1) {
            if (run == run_table) c.table_state = (isw_table_state_t)one_of(word, table_states);
            else c.image_state = (isw_image_state_t)one_of(word, image_states);
        } else if (sscanf(line, "partition %u %u %u %u %16s", &a[0], &a[1], &a[2], &a[3], text) == 5) {
            isw_partition_t *p = &c.table.entry[c.table.count++];
            *p = (isw_partition_t){.type = (uint8_t)a[0], .subtype = (uint8_t)a[1], .offset = a[2], .size = a[3]};
            strcpy(p->label, text);
        } else if (sscanf(line, "sha256 %79s", word) == 1) {
            c.want.has_sha256 = word[0] != '-';
            if (c.want.has_sha256) unhex(word, c.want.sha256, 32);
        } else if (sscanf(line, "name %32s", c.want.name) == 1 || sscanf(line, "version %32s", c.want.version) == 1 ||
                   sscanf(line, "length %u", &c.want.length) == 1 || sscanf(line, "slot %u", &c.image.slot) == 1 ||
                   sscanf(line, "flash %u", &c.flash) == 1) {
            continue;
        } else if (sscanf(line, "chip %u", &offset) == 1) {
            c.want.chip = (uint16_t)offset;
        } else {
            printf("%s: a line that nobody understands: %s", path, line);
            abort();
        }
    }
    fclose(f);
    return cases;
}

int main(void)
{
    int images = run_file("testdata/images.txt", run_image), tables = run_file("testdata/tables.txt", run_table);
    result("both files have cases", images > 0 && tables > 0);
    printf("formats: %d of %d checks passed, %d images and %d tables\n", ran - failed, ran, images, tables);
    return failed ? 1 : 0;
}
