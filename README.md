# Enchantment Descriptions for Horizon

A client-side [Horizon](https://github.com/Xileon-exe/horizon) port of
[Enchantment Descriptions](https://github.com/Darkhax-Minecraft/Enchantment-Descriptions)
by **Darkhax**: an enchanted book's tooltip lists each enchantment with a short description.

- 25 languages, taken from the original mod
- Every vanilla enchantment, plus the modded ones the original describes
- Client-side only: nothing is sent to the server

## Install

1. Download `ench_desc-0.3.0.hmod` from the [releases](../../releases) page.
2. Put it in Horizon's mods folder:
   - Windows: `%APPDATA%\horizon\horizon-mods\`
   - Linux: `~/.local/share/horizon/horizon-mods\`
3. Restart Horizon.

Keep only one `ench_desc` package in that folder at a time.

## Settings

**Options > Mods > Enchantment Descriptions**

| Setting | Default | Effect |
| --- | --- | --- |
| Enchantment descriptions | on | Master switch for the descriptions |
| Shift hint | on | Shows "Hold shift to view enchantment descriptions." while the lines wait for Shift |

Hold **Shift** over an enchanted book to read the descriptions.

## Build and CI

The crate builds inside a Horizon checkout, because `horizon-mod-api` is a path dependency on
`crates/horizon-mod-api`; see [BUILD.md](BUILD.md).

CI (`.github/workflows/ci.yml`) runs what a bare GitHub runner can run: `cargo fmt --check`,
`cargo test --locked` (including the guard that all 25 locales define the same settings keys) and a
locale consistency check. The workflow checks out the Horizon sources at a pinned commit so the
path dependency resolves. `./build.sh` and `cargo horizon-mod check` are **not** run in CI: they
need the pinned Horizon wasm toolchain and the host-import patch described in BUILD.md.

## Credits and license

Original mod: **Enchantment Descriptions** by **Darkhax**
([source](https://github.com/Darkhax-Minecraft/Enchantment-Descriptions),
[CurseForge](https://www.curseforge.com/minecraft/mc-mods/enchantment-descriptions),
[Modrinth](https://modrinth.com/mod/enchantment-descriptions)).

The language files and the logo are the original's and are redistributed under the LGPL 2.1.
The port is by **Xileon-exe** and is released under the **GNU Lesser General Public License 2.1**;
see [LICENSE](LICENSE) and [NOTICE.md](NOTICE.md).
