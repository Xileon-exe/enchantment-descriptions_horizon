# Parity ledger — Enchantment Descriptions → Horizon

Source of truth: the decompiled jar `EnchantmentDescriptions-fabric-MC26.2-26.2.0.2.jar`
(7 classes, Vineflower 1.11.1). Every behaviour below is a row; nothing is dropped silently.

Status: **ported** (behaves as the original), **approximated** (same intent, a stated difference),
**blocked** (the platform cannot do it, reason given), **out of scope** (a Java-only integration).

| # | Original behaviour | Evidence in the jar | Port | Status |
|---|---|---|---|---|
| 1 | Description line is inserted **right after each enchantment line**, per enchantment, while the tooltip is built | `MixinItemEnchants.sortedEnchantment` / `unsortedEnchantment`, `@Inject` after `Consumer.accept` ordinals 0 and 1 | `item_tooltip` matches each enchantment's own tooltip line by its rendered text and inserts the description after it, preserving order | ported |
| 2 | Both `minecraft:enchantments` and `minecraft:stored_enchantments` are read (an enchanted book's stored enchantments included) | `hasEnchantments`, `ItemEnchantments.addToTooltip` mixin | `stack_enchantments` reads both components from the stack patch | ported |
| 3 | `config.enabled` | `Config.enabled` | same key, same default `true`, and a live switch on the mod's page in Options > Mods (`Registrar::register_setting`, read with `setting_bool`): either off turns the descriptions off | ported, with a superset: the switch applies on the next tooltip, no restart |
| 4 | `only_on_books`: only when the stack is an enchanted book | `canDisplayDescription`, `Items.ENCHANTED_BOOK` | the enchantments are the stack's `stored_enchantments`, which only an enchanted book carries | equivalent for vanilla, and it costs no host call; a modded item carrying `stored_enchantments` would count as a book |
| 5 | `only_in_enchanting_table`: only while the enchanting table screen is open | `canDisplayDescription`, `instanceof EnchantmentScreen` | `screen_opening` and `screen_init_post` record the open screen's menu type; the check is that it is `minecraft:enchantment`, while a screen is open | approximated: Horizon reports every container screen as `inventory`, so the menu type is used instead of the screen class |
| 6 | `require_keybind`: descriptions only while shift is held | `isKeybindConditionMet`, `hasShiftDown` | removed in 0.3.1 with its config keys and its notice | removed: it was ported as `host.modifiers().shift()`, and it had no visible effect in game — Horizon's `item_tooltip` hands a mod a finished tooltip with no key state the game acts on; the author asked for the option to go, so the descriptions always show |
| 7 | `activate_text`, default translatable `enchdesc.activate.message` in dark gray | `Config.activate_text` | removed in 0.3.1 along with its key, its default and the `enchdesc.activate.message` strings | removed with the option it served (row 6) |
| 8 | `display_activate_text`: the activation line is added when the keybind is required and not held | `MixinItemStack.afterEnchantmentTooltips` at `RETURN` | removed in 0.3.1 with its config key and its switch on the mod's page | removed with the option it served (row 6) |
| 9 | `prefix` / `suffix`: empty components wrapped around each description | `insertDescriptions` | `prefix.copy() + description + suffix`, same order | ported |
| 10 | `style`, default `Style.EMPTY.withColor(DARK_GRAY)`, merged into the description only | `insertDescriptions`, `ComponentUtils.mergeStyles` | applied to the description's root only; prefix/suffix keep their own styles | ported |
| 11 | Description keys: for each of `desc`, `description`, `info`, try `enchantment.<ns>.<path>.<type>` then `…<type>.<level>`; first one the language has wins | `KEY_TYPES`, `getDescription(String, int)` | `logic::description_key`, same order, `host.translate(key).is_some()` is `Language.has` | ported |
| 12 | Second lookup: when the id-based keys are absent, the enchantment's own `description` component is used, and if it is translatable its key + `.` becomes the base | `getDescription(Holder, Identifier, int)` | not reproduced: the API exposes no enchantment definition text | approximated: the id-based keys are the only base, so an enchantment whose description lives under a different translatable key gets no description. Vanilla and conventional modded enchantments are unaffected |
| 13 | A missing description logs one warning per base key | `missingEnchants`, `LOG.warn` | `log::warn!` once per base key, capped at 1024 keys | ported |
| 14 | Config file: `config/enchdesc.json`, Prickle format (`//` comment, `//default`, `value`) | `ConfigManager.load("enchdesc", new Config())` | `register_configs` writes the same file with the same keys, comments and defaults; read back by a small Prickle/JSON reader. The file is `config/ench_desc.json`: Horizon names a mod's config after its id | ported, file renamed with the id |
| 15 | Config values may be Components and Styles (the three text fields, `style`) | `@Value public Component …`, `public Style style` | component objects (`text`, `translate`, `with`, `extra`, style fields) and legacy `§` strings are read | ported |
| 16 | The config is read once at startup | `ConfigManager.load` in a static initialiser | `config_loading` reads it; `config_reloading` also takes edits made while the game runs | ported (a superset: the original needs a restart) |
| 17 | A malformed config keeps the defaults | `ConfigManager` falls back to the schema's defaults | `config::parse` keeps every default when the file does not parse | ported |
| 18 | 25 language files, all description keys | `assets/enchdesc/lang/*.json` | shipped under `assets/ench_desc/lang/`, the original's keys and wording, plus every description the original's files lack: the four recent enchantments (`breach`, `density`, `wind_burst`, `lunge`), the last vanilla lines (`soul_speed` and `swift_sneak` in `de_de` and `es_ar`, `swift_sneak` in `bg_bg`, `es_cl`, `it_it`, `pl_pl`, `ta_in`) and thirteen keys in `es_es` (nine vanilla descriptions and the mod's four texts, the Spanish taken from the original's `es_mx` wording) — the port's own translations, since vanilla ships no description text at all — and the switch's two labels in all 25 | ported: every locale now carries all 43 vanilla descriptions; only `en_ca` keeps the original's few-string override, by design |
| 19 | Mod icon | `logo_enchdesc.png` | `icon.png` (80×80) | ported |
| 20 | `enchdesc.activate.message` wording | `en_us.json` | shipped in every locale in 0.3.0, removed in 0.3.1 with the option it served | removed (row 6) |
| 21 | JEI "Compatible Items" page title (`enchdesc.jei.compatible_items.title`) | lang key only; the JEI plugin is not in this jar | not implemented | out of scope: JEI is a Java mod and does not exist on Horizon. The key stays in the language files, unused |
| 22 | Mod Menu links (`fabric.mod.json` `custom.modmenu`) | metadata only | manifest `homepage` / `issues` (the port's repository) / `license` fill the Mods screen | ported |
| 23 | Entry points (`EnchantmentDescriptionsFabric`, `…FabricClient`) | no behaviour beyond a debug log | replaced by the Horizon `Hooks` impl | ported |
| 24 | `AccessorAbstractContainerScreen.hoveredSlot` | declared, never used by the mod's code | nothing to port | out of scope (dead code in the original) |
| 25 | Live on/off switches outside the config file | none in the jar | the mod's page in Options > Mods holds one toggle (`enabled`), kept by the game and read on every tooltip | new, Horizon-only |
| 26 | A description in the enchanting table's offer preview | none in the jar (the request asks for one) | not possible on this API: the clue line is built and drawn inside the client's station screen, no hook receives that tooltip, and a mod can read neither the offered enchantment ids and levels (no menu data slots) nor draw into the tooltip | blocked by the platform |

## Known differences, stated exactly

1. **Matching a line by its text.** The original is called with the enchantment holder in hand; Horizon
   hands a finished tooltip, so the port computes the line the game draws for that enchantment
   (`enchantment.<ns>.<path>` translated, plus the level in roman or numeric form, both accepted because
   Horizon's `numeric_enchants` tweak changes it) and inserts after the first unused line that reads
   exactly so. An enchantment whose tooltip name is not `enchantment.<ns>.<path>` (a custom
   `description` component key) cannot be matched or described — row 12.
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
   keeps the six calls it makes (`translate`, `text_string`, `enchantments`, `observed_screen_id`,
   `setting_bool`, `register_setting`) plus the transport, and
   `HORIZON_MOD_API_OWN_EXPORTS` answers `CALLS` with
   only the hooks of the mod's own `Hooks` impl; `BUILD.md` has both variables, and `tools/api-host-keep.patch` carries the rewrite.
5. **The enchanting table preview (row 26).** Horizon draws the offer clue
   (`container.enchant.clue`, `%s . . . ?`) itself, in the station screen, after building the lines
   with the enchantment's full name; no hook sees that tooltip, `screen_tooltip` fires only for a
   mod's own screen, and the offered ids and levels are menu data a mod cannot read. A description
   there would need a game-side hook (an offer/clue tooltip hook, or menu data slots), so this port
   does not offer the option rather than ship one that does nothing.

## Verification

Run, with the results:

- `cargo test` — 25 unit tests pass: key lookup order, level names and line forms, reading
  enchantment components, the default config file round-tripping to the defaults, a broken file
  keeping them, a 0.3.0 file still carrying the removed Shift option reading as the defaults,
  component and legacy-code parsing, JSON reading, the tooltip insertion — a description right
  after its own line, a name no line reads, two enchantments sharing a name, every line described,
  a numeric level suffix giving one candidate, a stack's stored enchantments read before its plain
  ones — and the two setting keys in all 25 locales.
- `./build.sh` (the `cargo horizon-mod build --wasm` above, with `HORIZON_MOD_API_HOST_KEEP` read
  from `tools/host-keep.txt`, then the import guard) — built against the game checkout at `2e7d2c6` with
  Rust `1.99.1`, producing `ench_desc.hmod` (2,802,919 bytes packed, id `ench_desc`, version 0.3.1,
  `mod.wasm` 11,053,950 bytes).
- The import guard passes on that build: the calls `src/` makes on `host` and `registrar` are
  exactly the six `tools/host-keep.txt` names, and the wasm imports exactly those six plus the
  `host`/`host_reply` transport — eight `horizon` names. The built `mod.wasm` has 200 imports in
  all: 8 `horizon`, 163 `env` (158 functions, one memory, one table, three globals) and 29 `GOT`
  globals (25 `GOT.func`, 4 `GOT.mem`). The full surface of the checkout would be 1518 names, and
  that is what a game one build older refuses.
- The guard catches the load trap that started this port: with `Registrar::register_setting`
  removed from `tools/host-keep.txt`, the build succeeds and its `mod.wasm` has 199 imports, 7 of them
  `horizon` — the call is answered with `unreachable!()` and leaves no import behind — and
  `build.sh` fails with `src calls Registrar::register_setting (src/lib.rs) but host-keep.txt does
  not name it`. Restoring the name rebuilds the same wasm (sha512 unchanged).
- `cargo horizon-mod check target/horizon-mod/ench_desc.hmod` — exit 0: `ench_desc 0.3.1 (mod, API
  0.2, client)`, 2,802,919 bytes, unsigned. The package it read holds 37 entries — `mod.wasm`, 25
  language files under `assets/ench_desc/lang/`, `icon.png`, the manifest, `LICENSE`, `Cargo.toml`,
  `Cargo.lock`, `README.md`, `NOTICE.md` and the four `src/*.rs` files; `docs/` and `tools/` stay
  out of it, as the packer takes a fixed list.
- The hook names the mod answers (`register`, `item_tooltip`, `screen_opening`, `screen_init_post`,
  `register_configs`, `config_loading`, `config_reloading`) are present in the built `mod.wasm`.
- The seven hooks exist in the game build this has to load on (`nightly-2026-11-22 · f1bb66f`): all
  seven names occur in `horizon-client.exe`, while `entity_enter_love_mode_pre` — the name the first
  build was refused over — occurs there not at all.
- `horizon-stage uses` on the checkout records `method:Hooks::item_tooltip` as
  `24b863dd2834cca80b241dc93255531e`, the same hash the `Appleskin-1.1.0.hmod` this game loads
  records for that hook: its signature did not change between the two builds. `method:Hooks::
  client_tick_post` has one hash across all three mods the game loads, built at `f00125f6`,
  `0a875da9` and `5ef7734f`: hook contracts hold across those builds.
- Every import is one of the three std modules or the transport: 163 `env` entries (158
  functions, one memory, one table, three globals), 29 `GOT` globals (25 `GOT.func`, 4 `GOT.mem`)
  and 8 `horizon` functions (the transport and the six calls above). No other module appears.
- The new call is the one this build links: the wasm's `ClientHost::setting_bool#2fa32581056a8165`
  is byte for byte the import `zoom.hmod`, `Appleskin-1.1.0.hmod` and `TotemCounter-0.2.0.hmod`
  carry and f1bb66f loads, and `Hooks::register` is a hook `zoom.hmod` answers on that build.
- The loader's `CALLS` answer really is the reduced one: the build script's recorded output has
  `cargo:rustc-cfg=horizon_mod_api_own_exports` for the wasm build, and the seven hook names it
  keeps are the only `Hooks` methods the mod implements.

Not verified: the tooltip as it draws in game, and the config file as the game writes it on first
run — no game was launched with this build. Nor does this run re-read the game's own
`horizon-wasm-std.wasm` (that file is not in this workspace) to match the 163 `env` and 29 `GOT`
imports against it name by name: what was measured here is the import section of the built wasm.
The delivery message lists what to look at.
