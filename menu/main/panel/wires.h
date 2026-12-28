#pragma once

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

// The lines between the chip and the panel, and what every controller is told in the same way.

void wires_open(void);
void wires_reset(void);

// Sends a command and reads the answer. Only before wires_start().
void wires_ask(uint8_t code, uint8_t *answer, int length);

// Gives the lines to the SPI driver. `busy_level` is that of the BUSY line while the panel works.
bool wires_start(int busy_level);

void wires_wait_ms(int ms);

void wires_command(uint8_t code, const void *data, size_t length);
#define COMMAND(code, ...) wires_command(code, (const uint8_t[]){__VA_ARGS__}, sizeof(const uint8_t[]){__VA_ARGS__})

// Waits until the panel has done what it was told.
void wires_ready(void);

// Starts a refresh and waits for its end.
void wires_refresh(uint8_t code);

// `count` rows of `frame` from row `from` on, `step` rows apart. Without a frame they are white. A command that takes a
// plane is followed by wires_listen(true), all its rows, and wires_listen(false).
void wires_listen(bool on);
void wires_rows(const uint8_t *frame, int from, int step, int count);
