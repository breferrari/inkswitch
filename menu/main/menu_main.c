#include <stdio.h>

#include "isw_crc.h"

void app_main(void)
{
    printf("inkswitch boot menu, crc check %08x\n", (unsigned)isw_crc32((const unsigned char *)"123456789", 9));
}
