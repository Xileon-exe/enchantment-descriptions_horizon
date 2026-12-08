#!/usr/bin/env python3
"""Locale parity: the shipped language files are the set the mod expects.

The original mod ships 25 locale files, and they do not all carry the same amount:
24 of them define the 43 vanilla enchantment descriptions, while `en_ca` is the
original's small British-English override of 6 (`mending`, `binding_curse`, the four
recent enchantments), which the game completes from `en_us`.

Checked here, for every file:

  * it is one of the 25 locales, and all 25 are present,
  * it is valid JSON with no duplicate key,
  * every value is a non-empty string,
  * it defines exactly the vanilla count its locale is meant to have,
  * it defines the two setting keys the mod registers, both non-empty: the game
    falls back to `en_us` for a key a file lacks, so a hole here is an Options > Mods
    row that reads English in that language.

Run: python tools/check_locales.py
"""

import glob
import json
import os
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
FOLDER = os.path.join(ROOT, "assets", "ench_desc", "lang")

LOCALES = [
    "bg_bg", "de_de", "en_ca", "en_us", "es_ar", "es_cl", "es_es", "es_mx", "fil_ph",
    "fr_fr", "it_it", "ja_jp", "ko_kr", "nl_be", "nl_nl", "pl_pl", "pt_br", "ru_ru",
    "sv_se", "ta_in", "tr_tr", "uk_ua", "vi_vn", "zh_cn", "zh_tw",
]

# `enchantment.minecraft.<path>` keys: the whole vanilla set in 24 locales, the
# original's 6 in `en_ca`.
VANILLA = 43
OVERRIDE = {"en_ca": 6}

SETTINGS = (
    "enchdesc.setting.enabled",
    "enchdesc.setting.enabled.tooltip",
)


def no_duplicates(pairs):
    seen = set()
    for key, _ in pairs:
        if key in seen:
            raise ValueError(f"duplicate key {key!r}")
        seen.add(key)
    return dict(pairs)


def main():
    problems = []
    paths = {os.path.basename(path)[:-5]: path for path in glob.glob(os.path.join(FOLDER, "*.json"))}
    missing = sorted(set(LOCALES) - set(paths))
    unexpected = sorted(set(paths) - set(LOCALES))
    if missing:
        problems.append(f"missing locales: {', '.join(missing)}")
    if unexpected:
        problems.append(f"unexpected locales: {', '.join(unexpected)}")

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
        for key, value in data.items():
            if not isinstance(value, str) or not value.strip():
                problems.append(f"{locale}: empty value for {key}")
        vanilla = [key for key in data if key.startswith("enchantment.minecraft.")]
        expected = OVERRIDE.get(locale, VANILLA)
        if len(vanilla) != expected:
            problems.append(
                f"{locale}: {len(vanilla)} vanilla descriptions, expected {expected}"
            )
        for key in SETTINGS:
            if key not in data:
                problems.append(f"{locale}: missing {key}")
            elif not data[key].strip():
                problems.append(f"{locale}: empty {key}")

    if problems:
        for problem in problems:
            print(problem, file=sys.stderr)
        return 1

    print(
        f"{len(LOCALES)} locales OK: valid JSON, no duplicate keys, "
        f"{VANILLA} vanilla descriptions in {len(LOCALES) - len(OVERRIDE)} and "
        f"{', '.join(f'{locale} {count}' for locale, count in sorted(OVERRIDE.items()))}, "
        f"both setting keys everywhere"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
