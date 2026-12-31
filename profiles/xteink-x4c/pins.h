// The Xteink X4C for the menu app: its pins and its keys. Read in freeink-sdk (commit 96fae03), docs/xteink-x4c-support.md and
// libs/hardware/BoardConfig.
#pragma once

// Pressed is low. The keys on the sides and Power are on the pins that the X4 Pro has them on. Left is a boot strap too. Power has to
// be an RTC pin: it wakes the chip.
#define ISW_PIN_PREVIOUS 0
#define ISW_PIN_NEXT 7
#define ISW_PIN_POWER 3
// The four below the screen. Back is on 9, and has nothing to do in the menu.
#define ISW_PIN_FRONT_PREVIOUS 5
#define ISW_PIN_FRONT_NEXT 2
#define ISW_PIN_FRONT_OK 8
#define ISW_KEYS \
    {ISW_PIN_POWER, ISW_KEY_SELECT}, {ISW_PIN_NEXT, ISW_KEY_NEXT}, {ISW_PIN_PREVIOUS, ISW_KEY_PREVIOUS}, \
    {ISW_PIN_FRONT_OK, ISW_KEY_SELECT}, {ISW_PIN_FRONT_NEXT, ISW_KEY_NEXT}, {ISW_PIN_FRONT_PREVIOUS, ISW_KEY_PREVIOUS}

#define ISW_PIN_RAIL 1 // high gives power to the panel
#define ISW_PIN_SCLK 12
#define ISW_PIN_MOSI 11 // the panel answers on the same line
#define ISW_PIN_CS 13
#define ISW_PIN_DC 14
#define ISW_PIN_RESET 10
#define ISW_PIN_BUSY 18

// The card, on SDMMC with one data line.
#define ISW_PIN_CARD_CLK 41
#define ISW_PIN_CARD_CMD 42
#define ISW_PIN_CARD_D0 40
#define ISW_PIN_CARD_POWER 6 // low gives power to the card
