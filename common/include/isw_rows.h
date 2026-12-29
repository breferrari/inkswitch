#pragma once

// Where the firmwares stand on the menu's screen, held upright. One home for the drawing and for a finger.

#define ISW_ROWS_LEFT 24
#define ISW_ROWS_WIDTH 432
#define ISW_ROWS_TOP 140
#define ISW_ROWS_STEP 130
#define ISW_ROWS_HEIGHT 110

// The slot whose row has this point, or -1.
int isw_row_at(int x, int y);
