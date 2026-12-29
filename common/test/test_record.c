#include <stdlib.h>
#include <string.h>

#include "check.h"
#include "isw_bytes.h"
#include "isw_crc.h"
#include "isw_record.h"

typedef uint8_t sector_t[ISW_SECTOR_BYTES];

static isw_record_t sample(uint32_t sequence, uint8_t chosen)
{
    isw_record_t r = {.sequence = sequence, .chosen = chosen, .otadata_seen = {7, 8}};
    strcpy(r.slot[0].name, "one");
    strcpy(r.slot[1].name, "two");
    memset(r.slot[1].sha256, 0xAB, 32);
    return r;
}

static void erase(sector_t s) { memset(s, 0xFF, sizeof(sector_t)); }

static void put(sector_t s, isw_record_t r)
{
    erase(s);
    if (!isw_record_encode(&r, s)) abort();
}

// Puts a right CRC at the end of a record that was changed by hand.
static void seal(sector_t s)
{
    uint16_t body = isw_get16(s + 6) - 4;
    isw_put32(s + body, isw_crc32(s, body));
}

// A whole record that a later version could have written: longer, with a right CRC.
static void put_later(sector_t s, uint32_t sequence)
{
    put(s, sample(sequence, 1));
    s[4] = 2;
    isw_put16(s + 6, 300);
    seal(s);
}

static bool same(const isw_record_t *a, const isw_record_t *b)
{
    uint8_t x[ISW_RECORD_ROOM], y[ISW_RECORD_ROOM];
    size_t n = isw_record_encode(a, x);
    return n && isw_record_encode(b, y) == n && memcmp(x, y, n) == 0;
}

static void test_shared_data(const char *file, size_t bytes, bool known)
{
    uint8_t want[ISW_RECORD_ROOM + 1], got[ISW_RECORD_ROOM];
    FILE *f = fopen(file, "rb");
    size_t n = f ? fread(want, 1, sizeof want, f) : 0;
    if (f) fclose(f);
    printf("%s\n", file);
    CHECK("the shared record has the length of the format", n == bytes);

    isw_record_t r = {0}, w = {.sequence = 0x01020304, .chosen = 1,
                               .layout_changed = true, .otadata_seen = {7, 8}};
    memcpy(w.slot[0].name, "first-firmware", 14);
    memcpy(w.slot[0].version, "1.2.3", 5);
    memset(w.displaced, 'd', 32);
    memset(w.slot[1].name, 'a', 32);
    memset(w.slot[1].version, 'v', 32);
    for (int i = 0; i < 32; i++) {
        w.slot[0].sha256[i] = (uint8_t)i;
        w.slot[1].sha256[i] = (uint8_t)(0x80 + i);
        if (known) w.displaced_sha256[i] = (uint8_t)(0x40 + i);
    }
    CHECK("the shared record is read", isw_record_decode(want, bytes, &r) == ISW_SECTOR_VALID && same(&r, &w));
    CHECK("the shared record is written, byte for byte", isw_record_encode(&w, got) == bytes && memcmp(got, want, bytes) == 0);
    if (!known) return;
    memset(w.displaced_sha256, 0, 32);
    int wrong = 0;
    for (size_t bit = ISW_RECORD_BYTES * 8; bit < bytes * 8; bit++) {
        want[bit / 8] ^= (uint8_t)(1u << bit % 8);
        if (isw_record_decode(want, bytes, &r) != ISW_SECTOR_VALID || !same(&r, &w)) wrong++;
        want[bit / 8] ^= (uint8_t)(1u << bit % 8);
    }
    for (size_t size = ISW_RECORD_BYTES; size < bytes; size++) {
        if (isw_record_decode(want, size, &r) != ISW_SECTOR_VALID || !same(&r, &w)) wrong++;
    }
    CHECK_EQUAL("with a damage or a cut behind the record, only the hash is not known", wrong, 0);
    w.sequence++;
    if (isw_record_encode(&w, want) != ISW_RECORD_BYTES) abort();
    CHECK("the hash behind an earlier record is not taken for this one's", isw_record_decode(want, bytes, &r) == ISW_SECTOR_VALID && same(&r, &w));
}

// NOR flash: an erase sets bits and a write clears them. A cut leaves everything before it done, and the byte it hits
// with any mix of old and new bits. A cut erase may leave that mix in the whole sector.
static void cut_write(const char *name, const sector_t kept, const sector_t target, int kept_at, bool with_hash)
{
    isw_record_t old, fresh, got;
    if (isw_record_decode(kept, ISW_SECTOR_BYTES, &old) != ISW_SECTOR_VALID) abort();
    const sector_t *in[2];
    static sector_t s;
    in[kept_at] = (const sector_t *)kept;
    in[1 - kept_at] = (const sector_t *)&s;

    isw_answer_t a = isw_record_choose(kept_at == 0 ? kept : target, kept_at == 0 ? target : kept, ISW_SECTOR_BYTES);
    CHECK(name, a.current == kept_at && a.next == 1 - kept_at && same(&a.record, &old));
    fresh = sample(isw_record_next_sequence(&a), 1 - old.chosen);
    isw_record_t without = fresh; // what a cut behind the record leaves
    if (with_hash) memset(fresh.displaced_sha256, 0xCD, 32);
    uint8_t bytes[ISW_RECORD_ROOM];
    int length = (int)isw_record_encode(&fresh, bytes);
    if (length != (with_hash ? ISW_RECORD_ROOM : ISW_RECORD_BYTES)) abort();

    int wrong = 0;
    for (int at = 0; at <= ISW_SECTOR_BYTES; at++) {
        for (int mix = 0; mix < 2; mix++) { // the erase, cut at `at`
            memcpy(s, target, sizeof s);
            memset(s, 0xFF, (size_t)at);
            for (int i = at; mix && i < ISW_SECTOR_BYTES; i++) s[i] |= (uint8_t)rand();
            a = isw_record_choose(*in[0], *in[1], ISW_SECTOR_BYTES);
            if (a.current != kept_at || !same(&a.record, &old)) wrong++;
        }
    }
    for (int at = 0; at <= length; at++) {
        for (int bits = 0; bits < 256; bits++) { // the write, cut in the byte `at`
            erase(s);
            memcpy(s, bytes, (size_t)at);
            if (at < length) s[at] = bytes[at] | (uint8_t)bits;
            a = isw_record_choose(*in[0], *in[1], ISW_SECTOR_BYTES);
            got = a.record;
            bool whole = memcmp(s, bytes, ISW_RECORD_BYTES) == 0;
            const isw_record_t *left = memcmp(s, bytes, (size_t)length) == 0 ? &fresh : &without;
            if (a.current != (whole ? 1 - kept_at : kept_at) || !same(&got, whole ? left : &old)) wrong++;
        }
    }
    CHECK(name, wrong == 0);
}

static void test_cuts(void)
{
    static sector_t ours, older, empty, later, hashed;
    isw_record_t missing = sample(5, 0);
    memset(missing.displaced_sha256, 0xEF, 32);
    put(hashed, missing);
    put(ours, sample(5, 0));
    put(older, sample(4, 1));
    erase(empty);
    put_later(later, 9);
    for (int at = 0; at < 2; at++) {
        cut_write("a cut over the older record leaves the newer one", ours, older, at, false);
        cut_write("the same for a record with the hash", ours, older, at, true);
        cut_write("and for one after it", hashed, older, at, false);
        cut_write("a cut over an empty sector leaves the record", ours, empty, at, false);
        cut_write("a cut over a later version leaves our record", ours, later, at, false);
    }
}

static void test_damage(void)
{
    static sector_t s;
    isw_record_t r;
    put(s, sample(5, 0));
    int seen = 0;
    for (int bit = 0; bit < ISW_RECORD_BYTES * 8; bit++) {
        s[bit / 8] ^= (uint8_t)(1 << bit % 8);
        if (isw_record_decode(s, sizeof s, &r) == ISW_SECTOR_UNUSABLE) seen++;
        s[bit / 8] ^= (uint8_t)(1 << bit % 8);
    }
    CHECK("each changed bit is noticed, and none looks like a later version", seen == ISW_RECORD_BYTES * 8);

    put_later(s, 5);
    s[100] ^= 1;
    CHECK("a later version with a wrong CRC is damaged", isw_record_decode(s, sizeof s, &r) == ISW_SECTOR_UNUSABLE);
    put_later(s, 5);
    CHECK("a later version is told apart", isw_record_decode(s, sizeof s, &r) == ISW_SECTOR_LATER);
    CHECK("a later version longer than what was read is not read", isw_record_decode(s, 299, &r) == ISW_SECTOR_UNUSABLE);
    put(s, sample(5, 0));
    CHECK("too few bytes are no record", isw_record_decode(s, ISW_RECORD_BYTES - 1, &r) == ISW_SECTOR_UNUSABLE);

    const struct { const char *name; int at; uint8_t value; } wrong[] = {
        {"slot 2 is refused", 12, 2}, {"2 in the unused byte is refused", 13, 2}, {"layout 2 is refused", 15, 2},
        {"version 0 is refused", 4, 0}, {"another length is refused", 6, 219},
    };
    for (size_t i = 0; i < sizeof wrong / sizeof *wrong; i++) {
        put(s, sample(5, 0));
        s[wrong[i].at] = wrong[i].value;
        seal(s);
        CHECK(wrong[i].name, isw_record_decode(s, sizeof s, &r) == ISW_SECTOR_UNUSABLE);
    }
    uint8_t out[ISW_RECORD_ROOM];
    isw_record_t bad = sample(5, 2);
    CHECK("slot 2 is not written", !isw_record_encode(&bad, out));
    put(s, sample(5, 0));
    s[13] = 1;
    seal(s);
    CHECK("1 in the unused byte is read", isw_record_decode(s, sizeof s, &r) == ISW_SECTOR_VALID);
}

static void expect(const char *name, const sector_t a, const sector_t b, isw_found_t found, int current, int next)
{
    isw_answer_t got = isw_record_choose(a, b, ISW_SECTOR_BYTES);
    CHECK(name, got.found == found && got.current == current && got.next == next);
}

static void test_choice(void)
{
    static sector_t five, six, empty, later, last, first, other_five;
    put(five, sample(5, 0));
    put(six, sample(6, 1));
    put(other_five, sample(5, 1));
    put(last, sample(0xFFFFFFFFu, 0));
    put(first, sample(0, 1));
    put_later(later, 9);
    erase(empty);

    expect("nothing", empty, empty, ISW_FOUND_NONE, -1, 0);
    expect("only the first", five, empty, ISW_FOUND, 0, 1);
    expect("only the second", empty, five, ISW_FOUND, 1, 0);
    expect("the second is newer", five, six, ISW_FOUND, 1, 0);
    expect("the first is newer", six, five, ISW_FOUND, 0, 1);
    expect("equal numbers: the first counts", five, other_five, ISW_FOUND, 0, 1);
    expect("equal numbers, the other way round", other_five, five, ISW_FOUND, 0, 1);
    expect("0 follows the highest number", last, first, ISW_FOUND, 1, 0);
    expect("0 follows the highest number, the other way round", first, last, ISW_FOUND, 0, 1);
    expect("a later version beside ours", later, five, ISW_FOUND_BESIDE_LATER, 1, 0);
    expect("ours beside a later version", five, later, ISW_FOUND_BESIDE_LATER, 0, 1);
    expect("a later version alone", empty, later, ISW_FOUND_ONLY_LATER, -1, 0);
    expect("two later versions: the first is written", later, later, ISW_FOUND_ONLY_LATER, -1, 0);

    static sector_t sectors[2];
    put_later(sectors[0], 9);
    put_later(sectors[1], 9);
    for (int i = 0; i < 4; i++) { // a choice after each other, over two later versions
        isw_answer_t a = isw_record_choose(sectors[0], sectors[1], ISW_SECTOR_BYTES);
        isw_record_t r = sample(isw_record_next_sequence(&a), (uint8_t)(i % 2));
        put(sectors[a.next], r);
        a = isw_record_choose(sectors[0], sectors[1], ISW_SECTOR_BYTES);
        CHECK("a choice over later versions is read back", a.current == i % 2 && same(&a.record, &r));
    }
}

static void test_what_a_start_writes(void)
{
    const isw_answer_t none = {.current = -1}, zero = {.current = 1, .record = {.chosen = 0}};
    CHECK("the choice that is recorded is not written again", !isw_record_must_write(&zero, 0, 0));
    CHECK("another choice is written", isw_record_must_write(&zero, 1, 0));
    CHECK("a record that otadata overtook is corrected", isw_record_must_write(&zero, 1, 1));
    CHECK("without a record, the slot used last writes none", !isw_record_must_write(&none, 1, 1));
    CHECK("without a record, a choice writes one", isw_record_must_write(&none, 0, 1));
    CHECK("without a record and otadata too", isw_record_must_write(&none, 0, -1));
}

int main(void)
{
    srand(1);
    test_shared_data("testdata/record-v1.bin", ISW_RECORD_BYTES, false);
    test_shared_data("testdata/record-v1-with-hash.bin", ISW_RECORD_ROOM, true);
    test_cuts();
    test_damage();
    test_choice();
    test_what_a_start_writes();
    return finish("record");
}
