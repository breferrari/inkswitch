#pragma once

// What the tests count with. Each test is a program of its own.
#include <stdio.h>

static int checks, failed;

#define CHECK(name, ok)                \
    do {                               \
        checks++;                      \
        if (!(ok)) {                   \
            failed++;                  \
            printf("FAIL %s\n", name); \
        }                              \
    } while (0)

#define CHECK_EQUAL(name, got, want)                                                   \
    do {                                                                               \
        long long got_ = (got), want_ = (want);                                        \
        CHECK(name, got_ == want_);                                                    \
        if (got_ != want_) printf("     got %lld, want %lld\n", got_, want_);          \
    } while (0)

// The end of main().
static inline int finish(const char *what)
{
    printf("%s: %d of %d checks passed\n", what, checks - failed, checks);
    return failed ? 1 : 0;
}
