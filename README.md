# Enchantment Descriptions for Horizon

A client-side [Horizon](https://github.com/Xileon-exe/horizon) port of
[Enchantment Descriptions](https://github.com/Darkhax-Minecraft/Enchantment-Descriptions)
by **Darkhax**: an enchanted book's tooltip lists each enchantment with a short
description.

## Download

Published version: **1.0.1**. `enchantment_descriptions.hmod` from the
[`v1.0.1` release](https://github.com/Xileon-exe/enchantment-descriptions_horizon/releases/tag/v1.0.1).
The tree is at **1.0.2**, which is not released yet; its changelog entry is below.
The release notes carry its sha256; this file is inside the package, so it cannot carry
the digest of the package that holds it.

## Install

1. Install it from the launcher's **Mods** page, or put the `.hmod` in Horizon's mods folder — Windows `%APPDATA%\horizon\horizon-mods\`,
   Linux `~/.local/share/horizon/horizon-mods/` — with no other `ench_desc` package
   beside it.
2. Restart Horizon.

## Settings

**Options > Mods > Enchantment Descriptions** holds one switch for the descriptions.
`config/ench_desc.json` in the game folder holds the rest (`only_on_books`,
`only_in_enchanting_table`, `prefix`, `suffix`, `style`); an edited file is picked up
while the game runs.

## Known limitations

- An enchantment the enchanting table offers shows no description: the clue on its
  three offer buttons is drawn by the client inside the station screen, and no hook
  hands that tooltip to a mod.
- An enchantment whose name is not the conventional `enchantment.<namespace>.<path>`
  key cannot be matched to its tooltip line, so it gets no description. The log says
  which one, once.

## Changelog

### 1.0.2

`enchdesc.activate.message` is in the 27 language files again: a config file
written by an older version still names that key, and no locale had a line for
it. The option that displayed the line was removed in 0.3.1, so nothing changes
on screen; the key is there so the name resolves everywhere.

- The 27 files carry 185 keys each, in `en_us` order.
- The package is built against the game's own SDK, `11cd443`; the host-keep patch
  and the `f1bb66f` target of 1.0.1 are gone from the build (`docs/BUILD.md`).
- `en_ud` is rebuilt with the game's own glyph table, and
  `tools/check_lang.py` now uses that table: the old one wrote `B` as
  `\U00010412`, which is outside the BMP, so the game had no glyph for it in
  any `en_ud` line.
- `tr_tr` translates `enchdesc.jei.compatible_items.title`, which still read
  "Compatible Items".

### 1.0.1

Every language file is complete. All 27 locales carry the same 184 keys as
`en_us`, in the same order: the 43 vanilla descriptions, the supported modded
enchantments and the switch labels. No behaviour change.

- `en_gb` (British English) and `en_ud` (the upside-down convention) are new.
- The 23 partial files are filled in, each key translated in its own language.
- `es_es` no longer carries 82 lines that describe other mods' enchantments.
- `tools/check_lang.py` checks the 27 files, the keys, their order and the
  placeholders.

### 1.0.0

The port is stable, and a 1.0.0 release. Tested in game over several days: an
enchanted book's tooltip shows each enchantment with its description, in 25
languages, and the switch and the config file both act on it. No behaviour change
since 0.3.2; this release is the version bump and the licence field.

- Licence field corrected to `LGPL-2.1-only`: the original ships the LGPL 2.1
text and grants no later version.

### 0.3.2

- `only_on_books` compares the item's own id, not a component it may carry.
- An enchantment no tooltip line matches, and a config file that does not parse,
  are logged once each.

## Build

`./prepare-sdk.sh` then `./build.sh`; [docs/BUILD.md](docs/BUILD.md) has the whole
procedure, and [docs/PARITY.md](docs/PARITY.md) the behaviour-by-behaviour ledger.

## Licence and credits

Original mod by **Darkhax** (LGPL-2.1-only). The language files and the logo are
the original's and are redistributed under that licence; the port is by **Xileon-exe
(Xileon-exe)**, also LGPL-2.1-only. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
