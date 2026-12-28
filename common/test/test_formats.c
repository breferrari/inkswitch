// Runs every case of testdata/images.txt. That file says what it holds.
#include <stdlib.h>
#include <string.h>

#include "check.h"
#include "isw_image.h"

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
    sparse_t image;
    isw_image_state_t image_state;
    isw_image_t want;
} case_t;

static void run_image(case_t *c)
{
    isw_image_t got;
    c->image.readable = c->image.slot;
    isw_image_state_t state = isw_image_read(read_sparse, &c->image, c->image.slot, &got);
    CHECK(c->name, state == c->image_state && got.chip == c->want.chip && got.length == c->want.length &&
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
    CHECK(c->name, refused && !c->image.badly_asked);
}

static int run_file(const char *path)
{
    static const char *const image_states[] = {"none", "broken", "no-details", "ok", NULL};
    static char line[1024], word[80];
    static case_t c;
    int cases = 0;
    unsigned offset;
    FILE *f = fopen(path, "r");
    if (!f) return 0;
    while (true) {
        bool more = fgets(line, sizeof line, f) != NULL;
        if (!more || sscanf(line, "case %79s", word) == 1) {
            if (cases) run_image(&c);
            if (!more) break;
            memset(&c, 0, sizeof c);
            strcpy(c.name, word);
            cases++;
        } else if (line[0] == '#' || line[0] == '\n') {
            continue;
        } else if (sscanf(line, "@%u %79s", &offset, word) == 2) {
            if (c.image.pieces == 24) abort();
            int i = c.image.pieces++;
            c.image.piece[i].offset = offset;
            c.image.piece[i].len = unhex(strchr(line, ' ') + 1, c.image.piece[i].bytes, 320);
        } else if (sscanf(line, "state %79s", word) == 1) {
            c.image_state = (isw_image_state_t)one_of(word, image_states);
        } else if (sscanf(line, "sha256 %79s", word) == 1) {
            c.want.has_sha256 = word[0] != '-';
            if (c.want.has_sha256) unhex(word, c.want.sha256, 32);
        } else if (sscanf(line, "name %32s", c.want.name) == 1 || sscanf(line, "version %32s", c.want.version) == 1 ||
                   sscanf(line, "length %u", &c.want.length) == 1 || sscanf(line, "slot %u", &c.image.slot) == 1) {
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
    int images = run_file("testdata/images.txt");
    CHECK("the file has cases", images > 0);
    printf("%d images. ", images);
    return finish("formats");
}
