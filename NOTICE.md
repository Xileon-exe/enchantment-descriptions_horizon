# NOTICE

This Horizon mod is a port of **Enchantment Descriptions** for Minecraft: Java Edition.

- Original mod: Enchantment Descriptions
- Author: Darkhax
- Source: https://github.com/Darkhax-Minecraft/Enchantment-Descriptions
- CurseForge: https://www.curseforge.com/minecraft/mc-mods/enchantment-descriptions
- Modrinth: https://modrinth.com/mod/enchantment-descriptions
- Licence: GNU Lesser General Public License 2.1, only (LGPL-2.1-only)

The port re-implements the original's behaviour against Horizon's mod API. It ships the original's
language files (25 locales, under `assets/ench_desc/lang/`) and its logo unchanged, under that
licence; the port's own Rust source is likewise released under the LGPL 2.1 only, as the original is.
The only additions to the language files are the descriptions the original's own files lack: the
four recent enchantments (`breach`, `density`, `wind_burst`, `lunge`), filled in every locale that
lacked them, and the remaining vanilla lines (`soul_speed` and `swift_sneak`, plus thirteen keys in
`es_es`). Those sentences are the port's own translations, worded after each file's own phrasing and,
in Spanish, after the original's `es_mx` file, since vanilla ships no description text at all. The
two labels of the port's switch in Options > Mods are in every locale: the port's own wording,
translated per file.

The licence text travels with the package: `LICENSE` is one of its entries, so a copy of this mod
carries the LGPL 2.1 only it is released under.

The description text in `assets/ench_desc/lang/` comes from the original jar, including the
descriptions the original ships for other mods (Go Fish, Shields+, Grapple Mod, Hunter's Return,
Better Archeology, Deeper Darker, Endless Biomes, Stalwart Dungeons, Dungeons Enchantments, Create
Stuff Additions, Improved EXP).
