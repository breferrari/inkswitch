#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// inkswitch's record: what the owner chose, and what was in the slots when it was last seen.
// It is kept twice, in two flash sectors. This header is the one definition of its format in C, for the loader and the
// menu app. The functions only work on bytes: the caller reads, erases and writes the flash.
//
// Every number is little-endian. The CRC-32 is the last field and covers everything before it.
//
//   0  magic "ISWR"        8  sequence         14  unused           24  slot 0: name, version, SHA-256
//   4  version, 16 bits   12  chosen slot      15  layout changed  120  slot 1: the same
//   6  length, 16 bits    13  unused, 0 or 1   16  otadata, twice  216  displaced, 248  CRC
//
// Behind the record, and only while it is known: 252 the SHA-256 of the displaced firmware, 284 a CRC-32 over the record's CRC
// and it. So it is never taken for that of another record. One over the whole record would not do: a CRC over something and
// its own CRC is the same for everything. Whoever reads the record alone loses nothing else, as each menu app and installer
// from before does.
#define ISW_RECORD_VERSION 1
#define ISW_RECORD_BYTES 252
#define ISW_RECORD_ROOM 288 // with what is behind it
#define ISW_SECTOR_BYTES 4096
#define ISW_RECORD_SUBTYPE 0x40 // of its partition, whose type is data

// As the image has them: filled up with zero bytes, and without one if the text is 32 bytes long.
typedef struct {
    char name[32];
    char version[32];
    uint8_t sha256[32];
} isw_identity_t;

typedef struct {
    uint32_t sequence;
    uint8_t chosen; // 0 or 1
    bool layout_changed;
    uint32_t otadata_seen[2]; // isw_undone.h says what is kept
    isw_identity_t slot[2];
    char displaced[32]; // the name of the firmware that an update overwrote, if layout_changed
    uint8_t displaced_sha256[32]; // the one that its image carried. All zero if that is not known
} isw_record_t;

typedef enum {
    ISW_SECTOR_UNUSABLE, // empty, or damaged
    ISW_SECTOR_LATER,    // whole, and written by a later version: its fields are not read
    ISW_SECTOR_VALID,
} isw_sector_state_t;

typedef enum {
    ISW_FOUND_NONE,
    ISW_FOUND_ONLY_LATER,
    ISW_FOUND,
    ISW_FOUND_BESIDE_LATER, // ours may hold an old choice
} isw_found_t;

typedef struct {
    isw_found_t found;
    int current;         // the sector that counts, or -1 if there is no record of ours
    int next;            // the sector for the next write. Never the one that counts
    isw_record_t record; // all zero if current is -1
} isw_answer_t;

// How many bytes to write. 0, and nothing in `out`, if a field holds what a reader of the record would refuse.
size_t isw_record_encode(const isw_record_t *record, uint8_t out[ISW_RECORD_ROOM]);

// `sector` holds the first `size` bytes of a sector. `record` is written only for ISW_SECTOR_VALID.
isw_sector_state_t isw_record_decode(const uint8_t *sector, size_t size, isw_record_t *record);

// Which of the two sectors counts, and where the next write goes.
isw_answer_t isw_record_choose(const uint8_t *sector0, const uint8_t *sector1, size_t size);

// The sequence number for the write that follows `answer`.
uint32_t isw_record_next_sequence(const isw_answer_t *answer);

// Whether a start of `slot` has to be written down. `last` is the slot that otadata names, or -1. Without a record of ours
// one is made only for a choice that changes something.
bool isw_record_must_write(const isw_answer_t *answer, int slot, int last);
