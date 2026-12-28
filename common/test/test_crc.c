#include "check.h"
#include "isw_crc.h"

int main(void)
{
    CHECK_EQUAL("the standard check value", isw_crc32((const unsigned char *)"123456789", 9), 0xCBF43926u);
    CHECK_EQUAL("no bytes", isw_crc32((const unsigned char *)"", 0), 0u);
    return finish("crc");
}
