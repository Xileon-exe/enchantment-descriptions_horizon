<div align="center">

<img src="icon.png" width="96" alt="Enchantment Descriptions icon">

# Enchantment Descriptions

[![Horizon](https://img.shields.io/badge/Horizon-26.4.1-2cc4d6?style=flat-square)](https://github.com/horizon-rust/horizon)
[![Minecraft](https://img.shields.io/badge/Minecraft-Java%2026.4.1-62b47a?style=flat-square)](https://www.minecraft.net)
[![Nightly](https://img.shields.io/badge/nightly-2026--12--23%204d72ee1-8957e5?style=flat-square)](#install)
[![Version](https://img.shields.io/badge/version-1.0.5-2cc4d6?style=flat-square)](https://github.com/Xileon-exe/enchantment-descriptions_horizon/releases)
[![Licence](https://img.shields.io/badge/licence-LGPL--2.1--only-blue?style=flat-square)](LICENSE)

**Lists what each enchantment does on an enchanted book's tooltip.**
[What it is](#what-it-is) | [What it does](#what-it-does) | [Why this port](#why-this-port) | [Install](#install) | [Settings](#settings) | [Development](#development) | [Contributors](#contributors) | [Credits](#credits) | [Licence](#licence)

</div>

## What it is

Enchantment Descriptions is a client mod for Horizon, the Minecraft: Java Edition 26.4.1 client written in Rust. The game names an enchantment but says nothing about what it does: Sharpness V tells you nothing if you do not know the mod. The mod adds one short line under each enchantment in an item's tooltip, in the language of the game, and covers the vanilla enchantments and the ones that content mods add.

## What it does

### In tooltips

An item with enchantments shows each one with its description under the name. The lines follow the item's own tooltip, so they scroll and wrap with it. The description text comes from the original's language files, in the player's own language: 27 language files ship in the package, and English is the fallback for the others.

### Enchantments from content mods

An enchantment added by another mod gets a description when the original has a line for it. The port ships those lines for Go Fish, Shields+, Grapple Mod, Hunter's Return, Better Archeology, Deeper Darker, Endless Biomes, Stalwart Dungeons, Dungeons Enchantments, Create Stuff Additions and Improved EXP.

### The switch and the config file

The mod's page in **Options → Mods** has one switch: **Enchantment descriptions**. The file `config/ench_desc.json` holds the rest, with a comment and a default beside each value:

- `enabled` (default `true`): the mod and its features.
- `only_on_books` (default `false`): descriptions only when the item is an enchanted book.
- `only_in_enchanting_table` (default `false`): descriptions only while the enchanting table's screen is open.
- `prefix`, `suffix` (default empty): text placed before and after each description.
- `style` (default empty): the description's style.

An edited file is read while the game runs, so the change applies on the next tooltip without a restart.

## Why this port

- **The description is a tooltip line, not a screen.** The port appends to the lines the game is about to draw, so the tooltip keeps its own layout, colours and scrolling.
- **The original's files and words.** The port ships the original's language files and keeps its keys, so every description is the one the original's own users see, translated the same way.
- **The config file is the original's.** Same names, same defaults, same comments, and the switch on the mod's page writes the same `enabled` value the file holds, so the two cannot disagree.
- **One read per tooltip.** The config is parsed when it changes, not per frame, and the tooltip path only picks the lines it needs.
- **27 languages, 25 unit tests.** The tests cover the config parsing, the prefix and suffix, the book-only and table-only filters and the tooltip payload; they need no game.

Two limits are known and stay: an enchantment the enchanting table offers shows no description, because no hook gives that tooltip to a mod, and an enchantment whose name does not use the usual `enchantment.<namespace>.<path>` key gets none.

## Install

1. Download `enchantment_descriptions.hmod` from the [releases page](https://github.com/Xileon-exe/enchantment-descriptions_horizon/releases).
2. Put it in `%APPDATA%\horizon\horizon-mods\`.
3. Enable **Enchantment Descriptions** in **Options → Mods** if it is not already on.
4. Press **Play**.

The package is compiled against the pinned Nightly, Horizon build `4d72ee1` (Nightly 2026-12-23). A package built for another build is refused at load time: install the version that names the build you play.

## Settings

| Setting | Default | What it does |
| --- | --- | --- |
| Enchantment descriptions | On | Shows each enchantment's description under its name in item tooltips. |

The rest is in `config/ench_desc.json`, which the game reads while it runs:

| Key | Default | What it does |
| --- | --- | --- |
| `enabled` | `true` | Turns the mod and its features on or off. |
| `only_on_books` | `false` | Shows descriptions only when the item is an enchanted book. |
| `only_in_enchanting_table` | `false` | Shows descriptions only while the enchanting table's screen is open. |
| `prefix` | empty | Text placed before each description. |
| `suffix` | empty | Text placed after each description. |
| `style` | empty | The style the description is drawn with. |

## Development

```sh
cargo horizon-mod build --wasm
```

This writes `target/horizon-mod/ench_desc.hmod`. The repository's `build.sh` wraps the same command and adds its import guard.

`cargo horizon-mod check` builds it for the host and for `wasm32` and reports what it uses of the API. `cargo test` runs the 25 unit tests; they need no game and no host.

The build is pinned to Horizon `4d72ee1`. To follow a newer Nightly, update the SDK pin in `Cargo.toml` (`[package.metadata.horizon]`) and the `sha512` in `horizon-mod.toml` after the rebuild, then run `cargo horizon-mod check` again.

### Project layout

```text
src/lib.rs     the hook: item tooltips, the switch and the config file
src/config.rs  the config file, its defaults and its parser
assets/ench_desc/lang/  the descriptions and the settings text (27 files)
tools/         the import guard and the label generator the build script uses
horizon-mod.toml        mod manifest and the package pin
Cargo.toml              Rust crate and pinned SDK build
```

## Contributors

- **[Xileon-exe](https://github.com/Xileon-exe)**: the Horizon port and its documentation.
- **[Darkhax](https://github.com/Darkhax)**: the original Enchantment Descriptions, and the language files the port ships.

## Credits

- **Original mod:** Enchantment Descriptions by [Darkhax](https://github.com/Darkhax), [Darkhax-Minecraft/Enchantment-Descriptions](https://github.com/Darkhax-Minecraft/Enchantment-Descriptions), released under the **GNU Lesser General Public License 2.1 only**. The port ships the original's language files and logo under that licence, keeps its copyright and licence notices in `LICENSE` and `NOTICE.md` inside the package, and is itself released under the LGPL 2.1 only.

See [`NOTICE.md`](NOTICE.md) for the full attribution.

## Licence

**LGPL-2.1-only**. See [`LICENSE`](LICENSE).

Not affiliated with or endorsed by Mojang Studios, Microsoft, Darkhax or the Horizon team.
