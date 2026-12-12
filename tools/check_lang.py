#!/usr/bin/env python3
"""Every language file is a full translation of `en_us`.

`en_us` is the reference: its 184 keys, in its order. For every locale file,
this checks that

  * the file set is exactly the 27 locales, all present, nothing else,
  * it is valid UTF-8 and valid JSON with no duplicate key,
  * it holds exactly the 184 keys of `en_us`, in the same order, none extra,
  * no value is empty, a placeholder left behind (`TODO`, `%s` copied by
    mistake in the wrong count) or a copy of the English line,
  * `en_ud` carries the same keys with flipped text, and `en_gb` is not a copy
    of `en_us`.

A translated line may legitimately equal the English one (a name such as
`JEI` or a one-word technical label), so the equality test only flags a line
whose English source is a full sentence.

Run: python tools/check_lang.py
"""

import glob
import json
import os
import sys
import unicodedata

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FOLDER = os.path.join(ROOT, "assets", "ench_desc", "lang")
REFERENCE = "en_us"

LOCALES = [
    "bg_bg", "de_de", "en_ca", "en_gb", "en_ud", "en_us", "es_ar", "es_cl", "es_es",
    "es_mx", "fil_ph", "fr_fr", "it_it", "ja_jp", "ko_kr", "nl_be", "nl_nl", "pl_pl",
    "pt_br", "ru_ru", "sv_se", "ta_in", "tr_tr", "uk_ua", "vi_vn", "zh_cn", "zh_tw",
]

# Placeholder tokens a line may carry; the count must match the English line.
PLACEHOLDERS = ("%s", "%d")

# Lines that are allowed to read the same in another language: a name, an
# acronym, a URL, or an enchantment word every language keeps.
ALLOWED_SAME = {
    "enchantment.gofish.deepfry.desc",
}

# Text of a key in `en_ud` is the `en_us` line upside down; this is the map the
# game's own `en_ud` uses.
FLIP = {
    "a": "\u0250", "b": "q", "c": "\u0254", "d": "p", "e": "\u01dd", "f": "\u025f",
    "g": "\u0183", "h": "\u0265", "i": "\u1d09", "j": "\u027e", "k": "\u029e", "l": "l",
    "m": "\u026f", "n": "u", "o": "o", "p": "d", "q": "b", "r": "\u0279", "s": "s",
    "t": "\u0287", "u": "n", "v": "\u028c", "w": "\u028d", "x": "x", "y": "\u028e",
    "z": "z", "A": "\u2200", "B": "\U00010412", "C": "\u0186", "D": "\u15e1", "E": "\u018e",
    "F": "\u2132", "G": "\u2141", "H": "H", "I": "I", "J": "\u017f", "K": "\u029e",
    "L": "\u02e5", "M": "W", "N": "N", "O": "O", "P": "\u0500", "Q": "\u038c",
    "R": "\u1d1a", "S": "S", "T": "\u22a5", "U": "\u2229", "V": "\u039b", "W": "M",
    "X": "X", "Y": "\u2144", "Z": "Z", "0": "0", "1": "\u0196", "2": "\u1105",
    "3": "\u0190", "4": "\u3123", "5": "\u03db", "6": "9", "7": "\u3125", "8": "8",
    "9": "6", ".": "\u02d9", ",": "'", "!": "\u00a1", "?": "\u00bf", "'": ",",
    '"': "\u201e", "(": ")", ")": "(", "[": "]", "]": "[", "{": "}", "}": "{",
    ":": ":", ";": "\u061b", "-": "-", "_": "_", "/": "\\", "\\": "/",
}


def flipped(text):
    return "".join(FLIP.get(char, char) for char in reversed(text))


def no_duplicates(pairs):
    seen = set()
    for key, _ in pairs:
        if key in seen:
            raise ValueError(f"duplicate key {key!r}")
        seen.add(key)
    return dict(pairs)


def placeholders(text):
    return tuple(text.count(token) for token in PLACEHOLDERS)


def main():
    problems = []
    reference_path = os.path.join(FOLDER, REFERENCE + ".json")
    try:
        with open(reference_path, encoding="utf-8") as handle:
            reference = json.load(handle, object_pairs_hook=no_duplicates)
    except (OSError, UnicodeDecodeError, ValueError) as error:
        print(f"{REFERENCE}: {error}", file=sys.stderr)
        return 1
    order = list(reference)

    paths = {
        os.path.basename(path)[:-5]: path for path in glob.glob(os.path.join(FOLDER, "*.json"))
    }
    for name in sorted(set(LOCALES) - set(paths)):
        problems.append(f"missing locale: {name}")
    for name in sorted(set(paths) - set(LOCALES)):
        problems.append(f"unexpected locale: {name}")

    for locale in LOCALES:
        path = paths.get(locale)
        if path is None:
            continue
        try:
            with open(path, encoding="utf-8") as handle:
                data = json.load(handle, object_pairs_hook=no_duplicates)
        except (OSError, UnicodeDecodeError, ValueError) as error:
            problems.append(f"{locale}: {error}")
            continue
        if not isinstance(data, dict):
            problems.append(f"{locale}: not a JSON object")
            continue

        keys = list(data)
        for key in keys:
            if key not in reference:
                problems.append(f"{locale}: extra key {key}")
        for key in order:
            if key not in data:
                problems.append(f"{locale}: missing key {key}")
        if keys != [key for key in order if key in data]:
            first = next((a for a, b in zip(keys, order) if a != b), None)
            problems.append(f"{locale}: key order differs from {REFERENCE} (at {first})")

        for key, value in data.items():
            if not isinstance(value, str) or not value.strip():
                problems.append(f"{locale}: empty value for {key}")
                continue
            if "TODO" in value or "FIXME" in value:
                problems.append(f"{locale}: placeholder text in {key}")
                continue
            if key in reference and placeholders(value) != placeholders(reference[key]):
                problems.append(f"{locale}: placeholder count differs in {key}")
            if "\ufffd" in value:
                problems.append(f"{locale}: replacement character in {key}")
            if locale not in (REFERENCE, "en_ud", "en_ca", "en_gb") and key in reference:
                english = reference[key]
                if value == english and len(english.split()) > 3 and key not in ALLOWED_SAME:
                    problems.append(f"{locale}: English line copied in {key}")
            try:
                value.encode("utf-8")
            except UnicodeEncodeError:
                problems.append(f"{locale}: not UTF-8 encodable in {key}")

        if locale == "en_ud":
            for key in order:
                if key in data and key != "_comment":
                    expected = flipped(reference[key])
                    if data[key] != expected:
                        problems.append(f"en_ud: {key} is not the flipped en_us line")
        if locale == "en_gb" and keys and all(
            data.get(key) == reference.get(key) for key in order if not key.startswith("__")
        ):
            problems.append("en_gb: identical to en_us")
        try:
            unicodedata.normalize("NFC", "".join(data.values()))
        except (TypeError, ValueError):
            problems.append(f"{locale}: text does not normalise")

    if problems:
        for problem in problems:
            print(problem, file=sys.stderr)
        print(f"{len(problems)} problem(s)", file=sys.stderr)
        return 1

    print(f"{len(LOCALES)} locales OK: {len(order)} keys each, in {REFERENCE} order, no extras")
    return 0


if __name__ == "__main__":
    sys.exit(main())
