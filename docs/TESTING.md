# Testing in game

The port's logic is covered by `cargo test` (25 tests: key lookup, level names, line
matching and insertion, the config reader, the locale sets). What no test can reach is
the game side: the tooltip as it draws, the Options > Mods row, the config file the
game writes. No game was launched while building this package, so this is the recipe
for checking that half by hand.

It is written to be followed once per release, and every step names what a failure
looks like. Nothing here needs a debugger; the mod logs what it cannot place.

## Before starting

1. Copy the package into the instance's mods folder, with no other `ench_desc` package
   beside it (one id, one install):
   - Windows: `%APPDATA%\horizon\horizon-mods\`
   - Linux: `~/.local/share/horizon/horizon-mods/`
2. Start the game and load a world with cheats on, so `/give` works.
3. Have a look at the log once: the mod registers `enabled` and reads
   `config/ench_desc.json` (the file appears on this first run).

## The cases

### 1. An enchanted book

```
/give @s minecraft:enchanted_book[minecraft:stored_enchantments={levels:{"minecraft:mending":1,"minecraft:unbreaking":3,"minecraft:efficiency":5}}]
```

Hover it. **Expect** each enchantment line followed by one dark grey description
line, in the book's own order: `Mending` / its description / `Unbreaking III` / its
description / `Efficiency V` / its description. The descriptions are the language
file's wording, not English unless the game is in English.

**Fails as** a description under the wrong enchantment (line matching), a missing
one among correct ones (see case 7), or no descriptions at all (the switch).

### 2. An enchanted item that is not a book

```
/give @s minecraft:diamond_sword[minecraft:enchantments={levels:{"minecraft:sharpness":5}}]
```

Hover it. **Expect** the same treatment: `Sharpness V` then its description. The
original's default is `only_on_books: false`, so any enchanted item is described.

### 3. The enchanting table

Put an item and lapis in an enchanting table and hover the slots and the offer
buttons.

**Expect** the items in the table's slots to be described like anywhere else. The
three offer buttons (`Sharpness . . . ?`) show **no** description: the client draws
that clue itself, in the station screen, and no hook hands it to a mod (row 26 of the
ledger). That is the known limit, not a failure.

Then set `"only_in_enchanting_table": true` in `config/ench_desc.json` (the game
reloads a changed config within a second) and hover: descriptions only while the
enchanting table screen is open, gone beside it. The check is the open screen's menu
type, so an anvil or a chest counts as "not the enchanting table".

### 4. Shift

Hold Shift over a described book. **Expect** nothing to change. The original's
`require_keybind` and its notice were removed in 0.3.1 with the Shift option, because
Horizon's `item_tooltip` is handed a finished tooltip with no key state the game acts
on. The descriptions always show.

### 5. A config edit while the game runs

With the game open, change `"only_on_books"`'s `value` to `true` in
`config/ench_desc.json`, save, and hover a non-book enchanted item.

**Expect** the descriptions to stop on the next tooltip, without a restart: the game
re-reads a changed config and calls `config_reloading`. Set it back to `false` and
they return.

### 6. A broken config file

With the game open, replace the file's contents with `{ nope` and save.

**Expect** the same behaviour as the defaults (descriptions on), and one line in the
game log:

```
ench_desc: config/ench_desc.json does not parse (expected '"' at 2); keeping the defaults
```

The file is not overwritten: the game only writes a missing one. Restore the old
contents or delete the file to get a fresh default copy at the next start.

### 7. Options > Mods

Open **Options > Mods > Enchantment Descriptions** and turn the switch off, then
hover a described book. **Expect** no descriptions; turn it back on and they return
on the next tooltip. The row's two strings come from the language file
(`enchdesc.setting.enabled` and its `.tooltip`).

One thing to know when checking the row's *initial* state: the game asks mods for
their settings before it loads mod configs, so the switch starts at the registered
default (`enabled`'s value at that moment, `true`), not at what a `false` in the file
would suggest. A file that says `false` still switches the descriptions off — the mod
reads it on every tooltip and either off switch wins — so the file is honoured and
only the row's starting position cannot follow it. This is stated in the ledger's
known differences.

### 8. A language that is not English

Switch the game to, say, **Français** and hover a book. **Expect** the enchantment
names and the descriptions in French, and the Options > Mods row in French too
(`Descriptions des enchantements`).

Two locale facts worth checking on this pass:
- `en_ca` is the original's small override (6 descriptions): in Canadian English,
  those six are British wordings and everything else falls back to `en_us`.
- A locale that lacks a description key falls back to `en_us` for that one line, as
  the game does for any key.

### 9. The `numeric_enchants` tweak

Turn on Horizon's `numeric_enchants` tweak (if the instance has it) and hover the book
from case 1. **Expect** the level to read `Unbreaking 3` instead of `Unbreaking III`,
and the descriptions to land in the same places. The mod accepts both forms because
that tweak changes what the game draws.

### 10. A modded enchantment

With a datapack that adds an enchantment (`mymod:odd`), a book of it, and the keys
`enchantment.mymod.odd` and `enchantment.mymod.odd.desc` in a resource pack:

**Expect** `Odd Thing` followed by its description. The port builds the description
key from the id (`enchantment.mymod.odd.` + `desc`/`description`/`info`), exactly as
the original does, so any enchantment named by the usual key works.

An enchantment whose name comes from a custom `description` component key (not
`enchantment.<namespace>.<path>`) cannot be matched to its tooltip line, and its
description is not placed. That case logs once per enchantment:

```
ench_desc: no tooltip line reads mymod:odd (Odd Thing / Odd Thing 2); its description is not placed
```

and, if the language also lacks its description keys:

```
Enchantment enchantment.mymod.odd. does not have a description!
```

## Reading the log

Both lines are capped at 1024 distinct keys per session, so a broken enchantment
cannot flood the log while a tooltip is redrawn. `the game log` means Horizon's own
log file for the instance (the one its crash reports attach); the mod writes through
the `log` crate, like the rest of the client.

## What this recipe cannot tell you

- Whether the wasm loads at all: that is `tools/check-build.py` against the game
  binary, and the first row of the Options > Mods list.
- Whether the package is well formed: `cargo horizon-mod check` and
  `tools/check_imports.py` cover that without a game.
