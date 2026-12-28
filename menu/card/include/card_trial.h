#pragma once

// Only for tests/emulator, and never in a menu app that a reader gets: writes a firmware from the card into a slot, as an
// order in the flash says, and logs each step. The order is a text at TRIAL_ORDER of the partition coredump, behind the
// orders of the test apps: "back <slot> <path>", and then "spoil" to change a byte after the check.
#define TRIAL_ORDER 0x200

void card_trial(void);
