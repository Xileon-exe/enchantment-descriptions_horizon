# Release notes

## 1.0.9 — rebuilt for Horizon Nightly 2026-12-30

Rebuilt for Horizon Nightly 2026-12-30 (`66610a2`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.0.8.

## 1.0.8 — rebuilt for Horizon Nightly 2026-12-28

Rebuilt for Horizon Nightly 2026-12-28 (`0ee5716`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.0.7.

## 1.0.7 — rebuilt for Horizon Nightly 2026-12-27

Rebuilt for Horizon Nightly 2026-12-27 (`32847fd`, Minecraft 26.4.1). No behaviour, setting or translation change since 1.0.6.

## 1.0.6 — rebuilt for Horizon Nightly 2026-12-27

Rebuilt for Horizon Nightly 2026-12-27 (`050b304`, Minecraft 26.4.1). No behaviour, config or translation change since 1.0.5.

## 1.0.1

Every language file is now complete. The 27 locales each carry the 184 keys of
`en_us`, in the same order: the 43 vanilla descriptions, the supported modded
enchantments and the switch labels. No behaviour change, and the wasm is built
from the same source.

- `en_gb` (British English) and `en_ud` (the upside-down convention) are new.
- The 23 partial files are filled in. Every missing key has a translation in its
  own language, not a copy of the English line.
- `es_es` no longer carries 82 lines that describe other mods' enchantments.
- `tools/check_lang.py` checks the 27 files: the key set, the order, duplicate
  keys, empty values, placeholders, `en_ud` flipped from `en_us`, and `en_gb`
  not a copy of it.

Install: put `enchantment_descriptions.hmod` in `%APPDATA%\horizon\horizon-mods\`
(Linux: `~/.local/share/horizon/horizon-mods/`), with no other `ench_desc`
package beside it, then restart Horizon.

## 1.0.0

The port is stable. An enchanted book's tooltip shows each enchantment with its
description, in 25 languages. The licence field is `LGPL-2.1-only`, the
original's.

## 0.3.2

- `only_on_books` compares the item's own id, not a component it may carry.
- An enchantment no tooltip line matches, and a config file that does not parse,
  are logged once each.
