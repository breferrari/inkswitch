#include "isw_rows.h"

int isw_row_at(int x, int y)
{
    if (x < ISW_ROWS_LEFT || x >= ISW_ROWS_LEFT + ISW_ROWS_WIDTH) return -1;
    for (int row = 0; row < 2; row++) {
        int top = ISW_ROWS_TOP + row * ISW_ROWS_STEP;
        if (y >= top && y < top + ISW_ROWS_HEIGHT) return row;
    }
    return -1;
}
