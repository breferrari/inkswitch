// The Xteink X4 Pro for the menu app: its pins and the panels it is sold with. Read in freeink-sdk (commit 4aee76c9),
// libs/hardware/BoardConfig, and seen to work in the emulator only. Unverified on a reader (principle VI).
#pragma once

// Pressed is low. Left is a boot strap too: held through a reset it enters download mode, seen on one reader on
// 2026-12-28. Which button may open the menu at a wake is not decided. Power has to be an RTC pin: it wakes the chip.
#define ISW_PIN_PREVIOUS 0
#define ISW_PIN_NEXT 7
#define ISW_PIN_POWER 3

#define ISW_PIN_RAIL 1 // high gives power to the panel
#define ISW_PIN_SCLK 12
#define ISW_PIN_MOSI 11 // the panel answers on the same line
#define ISW_PIN_CS 13
#define ISW_PIN_DC 18
#define ISW_PIN_RESET 14
#define ISW_PIN_BUSY 6

// The card, on SDMMC with one data line. Read in freeink-sdk (commit f588436f), the one in CrossPoint 2.1.0.
#define ISW_PIN_CARD_CLK 41
#define ISW_PIN_CARD_CMD 42
#define ISW_PIN_CARD_D0 40
#define ISW_PIN_CARD_POWER 5 // low gives power to the card
