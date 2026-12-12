# Parity ledger — Enchantment Descriptions → Horizon

Source of truth: the decompiled jar `EnchantmentDescriptions-fabric-MC26.2-26.2.0.2.jar`
(7 classes, Vineflower 1.11.1). Every behaviour below is a row; nothing is dropped silently.

Status: **ported** (behaves as the original), **approximated** (same intent, a stated difference),
**blocked** (the platform cannot do it, reason given), **out of scope** (a Java-only integration).

| # | Original behaviour | Evidence in the jar | Port | Status |
|---|---|---|---|---|
| 1 | Description line is inserted **right after each enchantment line**, per enchantment, while the tooltip is built | `MixinItemEnchants.sortedEnchantment` / `unsortedEnchantment`, `@Inject` after `Consumer.accept` ordinals 0 and 1 | `item_tooltip` matches each enchantment's own tooltip line by its rendered text and inserts the description after it, preserving order | ported |
| 2 | Both `minecraft:enchantments` and `minecraft:stored_enchantments` are read (an enchanted book's stored enchantments included) | `hasEnchantments`, `ItemEnchantments.addToTooltip` mixin | `stack_enchantments` reads both components from the stack patch | ported |
| 3 | `config.enabled` | `Config.enabled` | same key, same default `true`, read from the file on every tooltip, and a live switch on the mod's page in Options > Mods (`Registrar::register_setting`, seeded from the parsed config instead of a literal, read with `setting_bool`): either off turns the descriptions off | ported, with a superset: the switch applies on the next tooltip, no restart. The seed is the default `true`: the game asks for settings before it loads mod configs, see known difference 6 |
| 4 | `only_on_books`: only when the stack is an enchanted book | `canDisplayDescription`, `Items.ENCHANTED_BOOK` | the stack's item key against `Host::item_key("minecraft:enchanted_book")` | ported exactly, at the cost of one host call: the item's own id, not a component it might carry, so a modded item holding `stored_enchantments` no longer counts as a book |
| 5 | `only_in_enchanting_table`: only while the enchanting table screen is open | `canDisplayDescription`, `instanceof EnchantmentScreen` | `screen_opening` and `screen_init_post` record the open screen's menu type; the check is that it is `minecraft:enchantment`, while a screen is open | approximated: Horizon reports every container screen as `inventory`, so the menu type is used instead of the screen class |
| 6 | `require_keybind`: descriptions only while shift is held | `isKeybindConditionMet`, `hasShiftDown` | removed in 0.3.1 with its config keys and its notice | removed: it was ported as `host.modifiers().shift()`, and it had no visible effect in game — Horizon's `item_tooltip` hands a mod a finished tooltip with no key state the game acts on; the author asked for the option to go, so the descriptions always show |
| 7 | `activate_text`, default translatable `enchdesc.activate.message` in dark gray | `Config.activate_text` | removed in 0.3.1 along with its key, its default and the `enchdesc.activate.message` strings | removed with the option it served (row 6) |
| 8 | `display_activate_text`: the activation line is added when the keybind is required and not held | `MixinItemStack.afterEnchantmentTooltips` at `RETURN` | removed in 0.3.1 with its config key and its switch on the mod's page | removed with the option it served (row 6) |
| 9 | `prefix` / `suffix`: empty components wrapped around each description | `insertDescriptions` | `prefix.copy() + description + suffix`, same order | ported |
| 10 | `style`, default `Style.EMPTY.withColor(DARK_GRAY)`, merged into the description only | `insertDescriptions`, `ComponentUtils.mergeStyles` | applied to the description's root only; prefix/suffix keep their own styles | ported |
| 11 | Description keys: for each of `desc`, `description`, `info`, try `enchantment.<ns>.<path>.<type>` then `…<type>.<level>`; first one the language has wins | `KEY_TYPES`, `getDescription(String, int)` | `logic::description_key`, same order, `host.translate(key).is_some()` is `Language.has` | ported |
| 12 | Second lookup: when the id-based keys are absent, the enchantment's own `description` component is used, and if it is translatable its key + `.` becomes the base | `getDescription(Holder, Identifier, int)` | not reproduced: the API exposes no enchantment definition text | approximated: the id-based keys are the only base, so an enchantment whose description lives under a different translatable key gets no description. Vanilla and conventional modded enchantments are unaffected |
| 13 | A missing description logs one warning per base key | `missingEnchants`, `LOG.warn` | `log::warn!` once per base key, capped at 1024 keys, and a second warning once per enchantment whose name matches no tooltip line | ported, with one extra diagnostic |
| 14 | Config file: `config/enchdesc.json`, Prickle format (`//` comment, `//default`, `value`) | `ConfigManager.load("enchdesc", new Config())` | `register_configs` writes the same file with the same keys, comments and defaults; read back by a small Prickle/JSON reader. The file is `config/ench_desc.json`: Horizon names a mod's config after its id | ported, file renamed with the id |
| 15 | Config values may be Components and Styles (the three text fields, `style`) | `@Value public Component …`, `public Style style` | component objects (`text`, `translate`, `with`, `extra`, style fields) and legacy `§` strings are read | ported |
| 16 | The config is read once at startup | `ConfigManager.load` in a static initialiser | `config_loading` reads it; `config_reloading` also takes edits made while the game runs | ported (a superset: the original needs a restart) |
| 17 | A malformed config keeps the defaults | `ConfigManager` falls back to the schema's defaults | `config::parse` returns the reason and the caller keeps every default, logging one warning | ported, and the fallback is no longer silent |
| 18 | 25 language files, all description keys | `assets/enchdesc/lang/*.json` | shipped under `assets/ench_desc/lang/`, now 27 files and complete in every one: the 184 keys of `en_us` in its order, which are the 43 vanilla descriptions, the supported modded enchantments (Shields+, Dungeons Enchantments, Improved EXP and the rest), the JEI key the port does not use, and the switch's two labels. The original's files stop at 46–129 keys, so most of the lines are the port's own translations, written in each language. `en_gb` and `en_ud` are new; `en_ca` no longer keeps the original's 6-line override; `es_es` lost 82 lines that describe other mods' enchantments | ported: every locale carries every key |
| 19 | Mod icon | `logo_enchdesc.png` | `icon.png` (80×80) | ported |
| 20 | `enchdesc.activate.message` wording | `en_us.json` | shipped in every locale in 0.3.0, removed in 0.3.1 with the option it served | removed (row 6) |
| 21 | JEI "Compatible Items" page title (`enchdesc.jei.compatible_items.title`) | lang key only; the JEI plugin is not in this jar | not implemented | out of scope: JEI is a Java mod and does not exist on Horizon. The key stays in the language files, unused |
| 22 | Mod Menu links (`fabric.mod.json` `custom.modmenu`) | metadata only | manifest `homepage` / `issues` (the port's repository) / `license` fill the Mods screen | ported |
| 23 | Entry points (`EnchantmentDescriptionsFabric`, `…FabricClient`) | no behaviour beyond a debug log | replaced by the Horizon `Hooks` impl | ported |
| 24 | `AccessorAbstractContainerScreen.hoveredSlot` | declared, never used by the mod's code | nothing to port | out of scope (dead code in the original) |
| 25 | Live on/off switches outside the config file | none in the jar | the mod's page in Options > Mods holds one toggle (`enabled`), kept by the game and read on every tooltip; its registered default is `Config::default().enabled`, the only value available at registration | new, Horizon-only |
| 26 | A description in the enchanting table's offer preview | none in the jar (the request asks for one) | not possible on this API: the clue line is built and drawn inside the client's station screen, no hook receives that tooltip, and a mod can read neither the offered enchantment ids and levels (no menu data slots) nor draw into the tooltip | blocked by the platform |

## Known differences, stated exactly

1. **Matching a line by its text.** The original is called with the enchantment holder in hand; Horizon
   hands a finished tooltip, so the port computes the line the game draws for that enchantment
   (`enchantment.<ns>.<path>` translated, plus the level in roman or numeric form, both accepted because
   Horizon's `numeric_enchants` tweak changes it) and inserts after the first unused line that reads
   exactly so. An enchantment whose tooltip name is not `enchantment.<ns>.<path>` (a custom
   `description` component key) cannot be matched or described — row 12 — and the port logs one line
   naming it, once per enchantment, so a missing description in game can be told from a missing key.
2. **`only_in_enchanting_table`** keys on the open menu's type rather than the screen class, because
   Horizon draws every container screen as `inventory`; the tracked menu is the one `screen_opening`
   last reported, so the check is only true while that screen is still open.
3. **Warning text** goes to the game log through the `log` crate instead of the original's SLF4J logger.
4. **The build pin.** Horizon links every wasm import by name and compares the calls a mod answers
   with the game's own, so a guest built from a checkout names the whole surface of that checkout:
   1518 imports, and a `CALLS` answer that marks every hook of the checkout as one the mod
   implements. A game of another build refuses the first import or export it lacks — the first build
   of this port was refused over `Hooks::entity_enter_love_mode_pre`, a hook the checkout has, the
   game does not, and the mod never implemented. This port cuts both: `HORIZON_MOD_API_HOST_KEEP`
   keeps the seven calls it makes (`translate`, `text_string`, `enchantments`, `observed_screen_id`,
   `setting_bool`, `item_key`, `register_setting`) plus the transport, and
   `HORIZON_MOD_API_OWN_EXPORTS` answers `CALLS` with
   only the hooks of the mod's own `Hooks` impl; `BUILD.md` has both variables, and `tools/api-host-keep.patch` carries the rewrite.
5. **The enchanting table preview (row 26).** Horizon draws the offer clue
   (`container.enchant.clue`, `%s . . . ?`) itself, in the station screen, after building the lines
   with the enchantment's full name; no hook sees that tooltip, `screen_tooltip` fires only for a
   mod's own screen, and the offered ids and levels are menu data a mod cannot read. A description
   there would need a game-side hook (an offer/clue tooltip hook, or menu data slots), so this port
   does not offer the option rather than ship one that does nothing. `docs/API-REQUESTS.md` writes
   the request that would close it.
6. **The switch's starting position.** The game asks mods for their settings during startup and
   loads their config files after client setup (`native_configs_client_start`), so at registration
   the only value a mod holds is its own default: `enabled`'s `true`. A file that says `false`
   therefore cannot move the switch before the player sees it. The file is still honoured — it is read
   on every tooltip and either off switch wins — so a `false` in the file means no descriptions while
   the row still reads on until the player flips it. Closing this would need a client call that raises
   a registered setting's value after the config load, which the 0.2 API does not offer; the port does
   not write the setting itself, because that would turn every reload of the file into an override of
   the player's own choice.

## Verification

Measured on the shipped package (1.0.0), from the repository as it stands. A line that
was recorded in an earlier session and not re-run here says so.

- `cargo test` — 25 unit tests pass: the base key and the lookup order (`desc`,
  `description`, `info`, each plain then with the level), level names and the two line
  forms, reading `enchantments` and `stored_enchantments` components, the tooltip
  insertion (a description right after its own line, a name no line reads, two
  enchantments sharing a name, every line described, a numeric level suffix giving one
  candidate), the config reader (the default file round-tripping to the defaults, a
  value winning over its default, a broken file reported as an error, a 0.3.0 file
  still carrying the removed Shift option reading as the defaults, components and
  legacy `§` codes), the JSON reader, and the two setting keys in all 27 locales.
- `cargo +stable fmt --check` — clean.
- `./build.sh`, from the checkout `prepare-sdk.sh` prepares at `2e7d2c6` with Rust
  `1.99.1` (`rust-toolchain.toml`, passed to the build as `RUSTUP_TOOLCHAIN`):
  `tools/host-keep.txt` supplies seven calls, and the guard passes on the package it
  wrote — the wasm imports exactly those seven plus the `host`/`host_reply` transport.
  That is **nine `horizon` names**, each with its layout hash:

  ```
  ClientHost::translate#a0deb3b5f9ce7563
  ClientHost::text_string#a54dc2dfa00f09fa
  ClientHost::enchantments#170ba5de759d0ff0
  ClientHost::observed_screen_id#bc80394d587d7fb3
  ClientHost::setting_bool#2fa32581056a8165
  Host::item_key#645dc511826c9fa3
  Registrar::register_setting#5d8b90fbcef4eaac
  host, host_reply
  ```

- The built `mod.wasm` has **201 imports in all**: 9 `horizon`, 163 `env` (158
  functions, one memory, one table, three globals) and 29 `GOT` globals (25
  `GOT.func`, 4 `GOT.mem`). No other module appears. *(Recorded earlier, not re-run:
  the untouched surface of that checkout is 1518 imports, which is what a game one
  build older refuses.)*
- The package: `ench_desc.hmod`, **2,884,256 bytes**, id `ench_desc`, version `1.0.1`,
  `api = "0.2"`, `side = "client"`; its `mod.wasm` is **11,061,515 bytes** with sha512
  `bc04aa61258dc73b7f971c55c263a11fa6e4dc1027c312752c072017099e05ec9d049b5afdb90223367cfe852b125f91f8631a8e6c120d86d4a1bba56071eb5c`,
  and the manifest's `[wasm] sha512` is that same digest. The archive is a valid zip
  (`testzip()` reports no bad entry) holding 39 entries: the manifest, `mod.wasm`,
  `icon.png`, 27 language files under `assets/ench_desc/lang/`, `Cargo.toml`,
  `Cargo.lock`, `README.md`, `NOTICE.md`, `LICENSE` and the four `src/*.rs` files.
  `docs/` and `tools/` stay out of it, as the packer's layout has no room for them.
- `cargo horizon-mod check target/horizon-mod/ench_desc.hmod` — exit 0:
  `ench_desc 1.0.1 (mod, API 0.2, client)`, 2,884,256 bytes, SHA-256
  `3bd67b7e923647be97984d8255f99515b84ccaa0d16afca168aee2f93eb2f09c`, unsigned.
- `LICENSE` is inside that archive, not only in the repository: the same GNU LGPL 2.1
  text the original ships as `license_enchdesc.txt` (the FSF's own wrapping rather than
  the jar's reflowed copy; compared line by line, the wording is identical). That is
  the redistribution obligation, met where the redistributed bytes are.
- `tools/check_lang.py` — `27 locales OK: 184 keys each, in en_us order, no extras`:
  valid JSON, no duplicate key, no empty line, no English line left in a translated
  file, the same placeholders, `en_ud` flipped from `en_us` and `en_gb` not a copy.
- The import guard still catches the trap it was written for, in both directions: with
  `Registrar::register_setting` deleted from `tools/host-keep.txt`, the guard exits 1 on
  the package that was built and prints both — `src calls register_setting (src/lib.rs)
  but host-keep.txt does not name it` and `the wasm imports
  Registrar::register_setting but neither host-keep.txt nor the transport names it`.
- `tools/check-build.py` — **not run against a real game binary**: there is no
  `horizon-client.exe` on the machine this was built on. Its two paths were exercised
  against a file holding the expected names (seven calls and seven hooks found, exit 0)
  and the same file with `item_tooltip` removed (one `MISS`, exit 1). The real run is
  `python tools/check-build.py --exe <horizon-client.exe>` beside the build it targets.
- *Recorded earlier, not re-run here:* all seven hook names occur in `f1bb66f`'s
  `horizon-client.exe`, while `entity_enter_love_mode_pre` occurs there not at all;
  `method:Hooks::item_tooltip` records `24b863dd2834cca80b241dc93255531e` in that build
  and in `Appleskin-1.1.0.hmod`; `method:Hooks::client_tick_post` holds one hash across
  the three mods the game loads, built at `f00125f6`, `0a875da9` and `5ef7734f`.

Not verified: the tooltip as it draws in game, the Options > Mods row, and the config
file as the game writes it on first run — no game was launched with this package.
`docs/TESTING.md` is the recipe for those, case by case. The 163 `env` and 29 `GOT`
imports were not matched name by name against the game's own `horizon-wasm-std.wasm`,
which is not in this workspace.
