"""Measure the merged setting labels against the width the player sees cut.

    python tools/label_widths.py [tools/labels-long.json]

Widths are estimated from the client's glyph advances: the default font's
6-px cell for Latin and Cyrillic (the advance already includes the 1-px gap),
9 px for a 16-px hex-provider glyph (CJK, kana, Indic), 9 px for an em dash.
Each row gives the plain label, then the label followed by `: Off` with the
language's own separator and word, as the row draws `optionNameValue`.
The mod page's setting buttons are 310 px wide, so a row past ~295 px is the
one the widget really clips; 170 px is the limit the player reported.
"""

import json
import sys

ADVANCE = {
    " ": 4, "!": 2, '"': 4, "#": 6, "$": 6, "%": 6, "&": 6, "'": 2,
    "(": 4, ")": 4, "*": 4, "+": 6, ",": 2, "-": 6, ".": 2, "/": 6,
    "0": 6, "1": 6, "2": 6, "3": 6, "4": 6, "5": 6, "6": 6, "7": 6, "8": 6, "9": 6,
    ":": 2, ";": 2, "<": 5, "=": 6, ">": 5, "?": 6, "@": 7,
    "I": 4, "f": 5, "i": 2, "k": 5, "l": 3, "t": 4,
    "|": 2, "`": 3, "^": 6, "~": 7,
}

SEPARATOR = {"fr_fr": " : ", "zh_cn": "：", "zh_tw": "：", "ja_jp": "："}


def advance(char):
    if char in ADVANCE:
        return ADVANCE[char]
    code = ord(char)
    if char == "\u2014":  # em dash, from the hex provider
        return 9
    if code < 0x530:  # Latin, accents, Greek, Cyrillic: the default 6-px cell
        return 6
    return 9  # CJK, kana, Indic, from a 16-px hex glyph


def width(text):
    return sum(advance(char) for char in text)


def main():
    path = sys.argv[1] if len(sys.argv) > 1 else "tools/labels-long.json"
    with open(path, encoding="utf-8") as handle:
        labels = json.load(handle)
    print("%-6s %-4s %-6s %-6s %-6s %-6s" % ("locale", "key", "chars", "label", "+value", "cut"))
    worst = []
    for locale in sorted(labels):
        entry = labels[locale]
        for key, short in (("enabled", "E"), ("display_activate_text", "S")):
            text = entry[key]
            full = text + SEPARATOR.get(locale, ": ") + entry["off"]
            plain, together = width(text), width(full)
            cut = "295" if together > 295 else ("170" if plain > 170 else "")
            print("%-6s %-4s %-6d %-6d %-6d %-6s" % (locale, short, len(text), plain, together, cut))
            worst.append((together, plain, locale, key, text, len(text)))
    print()
    for together, plain, locale, key, text, chars in sorted(worst, reverse=True)[:5]:
        print("widest %-6s %-4s %3d chars, %3d px label, %3d px with value: %s" % (
            locale, key, chars, plain, together, text))


if __name__ == "__main__":
    main()
