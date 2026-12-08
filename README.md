# Enchantment Descriptions for Horizon

A client-side [Horizon](https://github.com/Xileon-exe/horizon) port of
[Enchantment Descriptions](https://github.com/Darkhax-Minecraft/Enchantment-Descriptions)
by **Darkhax**: an enchanted book's tooltip lists each enchantment with a short
description.

## Download

`Enchantment-Descriptions-0.3.2.hmod` from the [releases](../../releases) page. The
release notes carry its sha256; this file is inside the package, so it cannot carry
the digest of the package that holds it.

## Install

1. Put the `.hmod` in Horizon's mods folder — Windows `%APPDATA%\horizon\horizon-mods\`,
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

## Build

`./prepare-sdk.sh` then `./build.sh`; [docs/BUILD.md](docs/BUILD.md) has the whole
procedure, and [docs/PARITY.md](docs/PARITY.md) the behaviour-by-behaviour ledger.

## Licence and credits

Original mod by **Darkhax** (LGPL 2.1). The language files and the logo are the
original's and are redistributed under that licence; the port is by **Léo
(Xileon-exe)**, also LGPL 2.1. See [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
