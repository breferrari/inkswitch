# The shared C code, tested on a computer. Run: make -C common test
CC ?= cc
CFLAGS ?= -std=c11 -Wall -Wextra -Werror -Iinclude
SRC := $(wildcard src/*.c)
HEADERS := $(wildcard include/*.h)
TESTS := $(patsubst test/%.c,build/%,$(wildcard test/test_*.c))

test: $(TESTS)
	@for t in $(TESTS); do ./$$t || exit 1; done

build/%: test/%.c $(SRC) $(HEADERS)
	@mkdir -p build
	$(CC) $(CFLAGS) -o $@ $< $(SRC)

clean:
	rm -rf build

.PHONY: test clean
