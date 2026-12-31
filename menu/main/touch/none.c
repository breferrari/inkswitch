// For a reader without a touch chip. It leaves every pin alone.
#include "chip.h"

bool chip_open(void)
{
    return false;
}

bool chip_look(isw_finger_t *finger, int *x, int *y)
{
    (void)x;
    (void)y;
    *finger = ISW_FINGER_SAME;
    return false;
}

void chip_close(bool asleep)
{
    (void)asleep;
}
