#include <stdio.h>
#include <string.h>

#include "isw_crc.h"

static int failed;

static void check(const char *name, uint32_t got, uint32_t want)
{
    if (got != want) {
        failed++;
        printf("FAIL %s: got %08x, want %08x\n", name, (unsigned)got, (unsigned)want);
    }
}

int main(void)
{
    check("the standard check value", isw_crc32((const unsigned char *)"123456789", 9), 0xCBF43926u);
    check("no bytes", isw_crc32((const unsigned char *)"", 0), 0u);
    if (failed) return 1;
    printf("common: 2 checks passed\n");
    return 0;
}
