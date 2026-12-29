#!/usr/bin/env python3
"""Draws the menu app's font into outlines, dot for dot, for the page.

    python3 -m venv <folder> && <folder>/bin/pip install fonttools==4.69.1 brotli==1.2.1
    <folder>/bin/python web/fonts/spleen.py

It writes spleen-12x24.woff2 and spleen-16x32.woff2 beside itself. The same versions give the same files.
"""
import pathlib
import re

from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen

HERE = pathlib.Path(__file__).resolve().parent
SOURCE = HERE.parents[1] / "menu/main/screen/font.h"
FIRST, COUNT = 0x20, 95
DOT = 64  # units of the outline for one dot


def bitmaps(height):
    """The rows of each glyph, and how many bits a row has. The leftmost dot is the highest bit."""
    found = re.search(rf"uint(\d+)_t \w+\[{COUNT}\]\[{height}\] = \{{(.*?)\n\}};", SOURCE.read_text(), re.S)
    rows = [[int(x, 16) for x in re.findall(r"0x[0-9a-f]+", line)] for line in found[2].splitlines() if "0x" in line]
    if len(rows) != COUNT or any(len(row) != height for row in rows):
        raise SystemExit(f"{SOURCE} has no {COUNT} glyphs of {height} rows")
    return rows, int(found[1])


def runs(row, bits, width):
    """Where dots that touch begin and end in a row."""
    dots = "".join("1" if row >> (bits - 1 - x) & 1 else "0" for x in range(width))
    return [match.span() for match in re.finditer("1+", dots)]


def outline(glyph, bits, width, ascent):
    pen = TTGlyphPen(None)
    for y, row in enumerate(glyph):
        top, bottom = (ascent - y) * DOT, (ascent - y - 1) * DOT
        for begin, end in runs(row, bits, width):
            pen.moveTo((begin * DOT, bottom))
            for point in ((begin * DOT, top), (end * DOT, top), (end * DOT, bottom)):
                pen.lineTo(point)
            pen.closePath()
    return pen.glyph()


def make(width, height):
    glyphs, bits = bitmaps(height)
    descent = round(height * 0.2)
    ascent = height - descent
    names = [".notdef"] + [f"g{i}" for i in range(COUNT)]
    drawn = {name: outline(glyph, bits, width, ascent) for name, glyph in zip(names, [[0] * height] + glyphs)}
    font = FontBuilder(height * DOT)
    font.setupGlyphOrder(names)
    font.setupCharacterMap({FIRST + i: f"g{i}" for i in range(COUNT)})
    font.setupGlyf(drawn)
    font.setupHorizontalMetrics({n: (width * DOT, g.xMin if g.numberOfContours else 0) for n, g in drawn.items()})
    up, down = ascent * DOT, descent * DOT
    font.setupHorizontalHeader(ascent=up, descent=-down)
    font.setupNameTable({
        "familyName": "Spleen page",
        "styleName": "Regular",
        "copyright": "Copyright (c) 2018-2026 Frederic Cambus. BSD-2-Clause",
    })
    font.setupOS2(sTypoAscender=up, sTypoDescender=-down, usWinAscent=up, usWinDescent=down)
    font.setupPost()
    # No time of the day in the file.
    font.font.recalcTimestamp = False
    font.font["head"].created = font.font["head"].modified = 0
    font.font.flavor = "woff2"
    font.save(HERE / f"spleen-{width}x{height}.woff2")


make(12, 24)
make(16, 32)
