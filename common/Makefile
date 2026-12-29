# The shared C code, tested on a computer. Run: make -C common test
CC ?= cc
CFLAGS ?= -std=c11 -Wall -Wextra -Werror -Iinclude
SRC := $(wildcard src/*.c)
HEADERS := $(wildcard include/*.h test/*.h)
TESTS := $(patsubst test/%.c,build/%,$(wildcard test/test_*.c))

test: names $(TESTS)
	@for t in $(TESTS); do ./$$t || exit 1; done

build/%: test/%.c $(SRC) $(HEADERS)
	@mkdir -p build
	$(CC) $(CFLAGS) -o $@ $< $(SRC)

clean:
	rm -rf build

# Principle V: no model and no firmware is named in the code. The names are those of the profiles and the test data, and one
# firmware there that does not name itself. The copy of freeink-sdk is left out: it is not our
# code. What keeps ours out of that folder is CI alone, which checks the sum of each file there and their number.
NAMES := $(shell { sed -n 's/^name //p' testdata/images.txt; sed -n 's/^model = "\(.*\)"/\1/p' ../profiles/*/reader.toml | tr ' ' '\n'; echo crosspoint; } | sort -u | paste -sd '|' -)
names:
	@! find src include ../bootloader ../menu \( -name build -o -path ../menu/freeink/sdk \) -prune -o -type f \
		\( -name '*.c' -o -name '*.h' -o -name '*.cpp' \) -print0 | \
		xargs -0 grep -niwE '$(NAMES)' /dev/null

.PHONY: test names clean
