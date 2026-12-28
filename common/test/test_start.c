#include <stdio.h>
#include <string.h>

#include "isw_start.h"

#define MENU ISW_TRY_MENU

static const struct {
    const char *name;
    isw_start_t start;
    int named;
    isw_try_t order[ISW_TRIES];
} cases[] = {
    {"by hand, slot 0 chosen", ISW_BY_HAND, 0, {MENU, 0, 1}},
    {"by hand, slot 1 chosen", ISW_BY_HAND, 1, {MENU, 1, 0}},
    {"by hand, nothing chosen", ISW_BY_HAND, -1, {MENU, 0, 1}},
    {"go on with slot 0", ISW_GO_ON, 0, {0, MENU, 1}},
    {"go on with slot 1", ISW_GO_ON, 1, {1, MENU, 0}},
    {"go on, nothing chosen", ISW_GO_ON, -1, {MENU, 0, 1}},
    {"go on, otadata cannot be read", ISW_GO_ON, -99, {MENU, 0, 1}},
    {"go on, a slot that does not exist", ISW_GO_ON, 2, {MENU, 0, 1}},
};

int main(void)
{
    int failed = 0, count = sizeof cases / sizeof *cases;
    for (int i = 0; i < count; i++) {
        isw_try_t order[ISW_TRIES];
        isw_start_order(cases[i].start, cases[i].named, order);
        if (memcmp(order, cases[i].order, sizeof order)) {
            failed++;
            printf("FAIL %s: got %d %d %d\n", cases[i].name, order[0], order[1], order[2]);
        }
    }
    if (failed) return 1;
    printf("start: %d checks passed\n", count);
    return 0;
}
