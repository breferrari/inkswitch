#include "isw_back.h"

#include <string.h>

static uint32_t least(uint32_t a, uint32_t b)
{
    return a < b ? a : b;
}

static bool same_sum(const isw_sum_t *a, const isw_sum_t *b)
{
    return a->length == b->length && a->hashed == b->hashed && memcmp(a->hash, b->hash, sizeof a->hash) == 0;
}

static isw_back_result_t write_behind_first(const isw_back_t *job, uint32_t length)
{
    for (uint32_t at = ISW_PIECE; at < length; at += ISW_PIECE) {
        uint32_t some = least(ISW_PIECE, length - at);
        if (!job->read_file(job->file, at, job->piece, some)) return ISW_BACK_UNREADABLE;
        if (!job->write(job->slot, at, job->piece, some)) return ISW_BACK_NOT_WRITTEN;
    }
    return ISW_BACK_DONE;
}

isw_back_result_t isw_back(const isw_back_t *job, isw_whole_t *why)
{
    isw_sum_t sum;
    *why = isw_whole_file(job->read_file, job->file, job->file_size, job->slot_size, job->chip, job->hash, job->piece, &sum);
    if (*why == ISW_WHOLE && job->wanted && !same_sum(&sum, job->wanted)) *why = ISW_WHOLE_ANOTHER;
    if (*why != ISW_WHOLE) return ISW_BACK_REFUSED;
    uint32_t begins = least(ISW_PIECE, sum.length);
    if (!job->read_file(job->file, 0, job->first, begins)) {
        *why = ISW_WHOLE_UNREADABLE;
        return ISW_BACK_REFUSED;
    }

    // The block with the old header goes first.
    for (uint32_t at = 0; at < sum.length; at += ISW_BLOCK) {
        if (!job->erase(job->slot, at, least(ISW_BLOCK, job->slot_size - at))) return ISW_BACK_NOT_ERASED;
    }
    isw_back_result_t behind = write_behind_first(job, sum.length);
    if (behind != ISW_BACK_DONE) return behind;
    if (!isw_whole_same(job->read_slot, job->slot, &sum, job->hash, job->first, job->piece)) return ISW_BACK_NOT_SAME;

    if (job->before_first && !job->before_first(job->context)) return ISW_BACK_NOT_WRITTEN;
    bool written = job->write(job->slot, 0, job->first, begins);
    if (written && job->read_slot(job->slot, 0, job->piece, begins) && memcmp(job->piece, job->first, begins) == 0) {
        return ISW_BACK_DONE;
    }
    job->erase(job->slot, 0, ISW_PIECE);
    return written ? ISW_BACK_NOT_SAME : ISW_BACK_NOT_WRITTEN;
}
