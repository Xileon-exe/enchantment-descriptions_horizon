# Building the port

The project builds against a Horizon game checkout: `horizon-mod-api` is a path
dependency on `crates/horizon-mod-api`, so `cargo horizon-mod` uses that checkout's API
and no downloaded SDK. From 1.0.2 on, the tree builds against the game's own build: `Cargo.toml` pins SDK
`11cd443`, and `cargo horizon-mod build --wasm` is the whole build. Neither
`prepare-sdk.sh` nor `tools/api-host-keep.patch` is needed any more, because the
game this package is for carries every call the checkout generates; the sections
below describe the 1.0.0/1.0.1 route and stay as the record of it.

Every path below is from the mod's root.

## A fresh clone

```sh
./prepare-sdk.sh        # creates ../../horizon-sdk at the pinned commit, patches it, copies this repo into it
cd ../../horizon-sdk/mods/enchdesc
cargo test              # the pure logic: keys, level names, line matching and insertion, config
./build.sh              # target/horizon-mod/ench_desc.hmod, then the import guard
cargo horizon-mod check target/horizon-mod/ench_desc.hmod
```

`prepare-sdk.sh` is the only thing that makes the layout, and it is idempotent: run it
again and it changes nothing. It does three things, in this order.

1. **The checkout.** Missing? Fetched at the pinned commit with a sparse checkout of
   `crates/` and `tools/` (what the API generator reads; a whole game source tree is an
   order of magnitude larger). Present at another commit? Said so, and the package will
   record that build instead.
2. **The API patch.** `tools/api-host-keep.patch` is applied once; a second run detects
   it and skips. The script refuses to guess if the patch no longer fits the commit.
3. **The copy.** This repository is copied to `<checkout>/mods/enchdesc`, keeping that
   folder's `target/` so an incremental rebuild stays incremental. **That copy is
   generated and must never be edited**: `enchdesc-port` is the source, `mods/enchdesc`
   is a build mirror. `rust-toolchain.toml` is the one file left out of the copy —
   `cargo horizon-mod` packs by a fixed file list and refuses an unknown root entry, so
   the pin reaches the build as `RUSTUP_TOOLCHAIN`, which `build.sh` reads from the
   file.

Without step 2 a fresh checkout builds a guest that imports the whole surface of that
checkout (1518 names here) and answers `CALLS` with every hook it has; such a package is
refused at load by any game build that lacks one of those names, which is how this port
started (see `docs/PARITY.md`, known difference 4).

## The toolchain

`rust-toolchain.toml` pins `1.99.1`, the toolchain the shipped package records
(`[wasm] toolchain`). A different rustc produces a different wasm, so this is what lets
a rebuild reproduce the published sha512.

## The two build variables

Both are the patch in `tools/api-host-keep.patch`, applied once to a fresh checkout's
`crates/horizon-mod-api`:

- `HORIZON_MOD_API_HOST_KEEP` (`build.rs`): a guest built from a checkout imports every
  host call of that checkout (1518 here), and a game of another build refuses the first
  name it lacks. With the variable set, the generated guest answers `unreachable!()` for
  every call not listed, so the wasm imports only what this mod uses; the list is
  `tools/host-keep.txt`, seven names. Every host call the mod makes must be on it:
  `Registrar::register_setting` carries the Options > Mods switch, and a list without it
  answered that call with `unreachable!()`, so the mod trapped at load, not one call
  later. A call pruned this way leaves no import behind, so the build cannot notice a
  name missing from the list; `tools/check_imports.py` does. It reads the calls `src/`
  makes on `host` and `registrar`, requires `tools/host-keep.txt` to name exactly those,
  and requires the wasm's `horizon` imports to be exactly those plus the
  `host`/`host_reply` transport. The build itself still fails when the rewrite cannot
  keep its promises: a listed call sharing its method with a pruned one (the whole body
  goes, and the mod would trap where it called it), or a call the list does not name
  that survives the rewrite.

  The list's names are the *owners* the calls import under, which is not always
  `ClientHost`: the `keys` area's registry reads are answered by `Host`, so the book
  check is `Host::item_key` in the list while `src/` calls `host.item_key(…)`. The
  guard compares source calls and the list by method name for that reason, and the wasm
  by full name.
- `HORIZON_MOD_API_OWN_EXPORTS` (that crate's `build.rs` and
  `src/wire/wire_guest.rs`): the guest answers the loader's `CALLS` question with the
  checkout's whole call table, which marks every hook of the checkout as one the mod
  implements. A game build without one of those hooks then refuses the mod over that
  name, even though the mod never implements it. With the variable set, the answer keeps
  every import and only the exports of the hooks in the mod's own `Hooks` impl.

Rebuild for the game's own build when you have that source; then neither variable is
needed. `docs/API-EVALUATION.md` asks whether building against the target build's own
SDK would work, and why it was not switched to.

## The shipped package

`ench_desc.hmod`, version 1.0.1, id `ench_desc`, built this way against the checkout at
`2e7d2c6` with Rust `1.99.1`: 2,884,256 bytes, `mod.wasm` 11,061,515 bytes, 201 imports
in all (9 `horizon`, 163 `env`, 29 `GOT`), 39 entries. Its release asset is named
`Enchantment-Descriptions-1.0.1.hmod`; the same file is what `dist/` holds.

Horizon links wasm imports by name, so a mod built for one build only loads on a game
carrying the calls it names; the reduced surface here is what lets it load on a nearby
build (`f1bb66f`, Nightly 2026-11-22) whose API still has those seven calls and the seven
hooks the mod implements, but no longer has hooks the checkout gained since (for
example `entity_enter_love_mode_pre`, which the mod never answers).

## Checking the package against a game binary

```sh
python tools/check-build.py --exe <path to horizon-client.exe> [package.hmod]
```

It searches the binary for the seven call names the package imports and the seven hooks
it answers — the check `docs/PARITY.md` used to record by hand. The layout hash after
`#` is printed rather than searched for: the loader matches a call by name alone
(`crates/horizon-mod-wasm/src/calls.rs` strips the rest). It exits non-zero on a missing
name, which is what a package built for the wrong build looks like.

## The label variant (test package)

The client's mod page draws no tooltip for toggles and choices (only sliders get one), so
this package tests the fallback: short label, em dash, four-to-five word explanation in
one string. `ENCHDESC_SETTING_LABELS` is the switch, `short` by default; `--labels` (or
`ENCHDESC_SETTING_LABELS=long ./build.sh`) writes the second package. The normal package
and the language sources stay as they are.

```sh
./build.sh --labels                         # both packages
ENCHDESC_SETTING_LABELS=long ./build.sh     # the same switch, from the environment
```

The variant is packaging only: `tools/make_labels_variant.py` copies the normal `.hmod`
and replaces exactly one value per language file — `enchdesc.setting.enabled` — with the
string in `tools/labels-long.json`. The wasm, the manifest (same id `ench_desc`, so it
replaces the normal install) and the other entries are byte-identical, so both packages
carry the same wasm sha512. It is written as `ench_desc-1.0.0-labels.hmod`, beside the
normal package, and is not part of a release.

To test: remove or rename `Enchantment-Descriptions-1.0.0.hmod` in `horizon-mods/`, put
the variant there, restart the game. The id is the same, so the config file and the saved
setting values are kept. To go back, restore the normal package and remove the variant:
never leave both in `horizon-mods/`, they are one mod.

`python tools/label_widths.py` prints each merged label's character count and its
estimated width at GUI scale 1 from the client's glyph advances (6 px Latin/Cyrillic,
9 px CJK/Indic, 9 px em dash), alone and with the value the row appends. The setting row
is a 310 px button and the label is clipped to its widget, so ~295 px is where the client
really cuts; 170 px is the width the player reported. At 170 px no merged label with a
four-word explanation fits: the longest here is 285 px with its value (`es_es`,
`enabled`).

## Installing

1. Package (or take the shipped `Enchantment-Descriptions-1.0.0.hmod`).
2. Put it in the instance's `horizon-mods/` folder.
3. Restart the whole game (mods are read at start).
4. The config file appears at `config/ench_desc.json` on first run (the file is named
   after the mod id, as Horizon requires). Its options are the original's:
   `enabled` (also a switch on the mod's page), `only_on_books`,
   `only_in_enchanting_table`, `prefix`, `suffix`, `style`. The original's
   `require_keybind`, `activate_text` and `display_activate_text` are gone; a file that
   still has them reads fine, they are ignored.

`docs/TESTING.md` is the in-game recipe: what to hover, what to edit, and what the log
says when something cannot be placed.

## Layout

| Path | What |
|---|---|
| `src/lib.rs` | the hooks: the Options > Mods switch, config registration, screen tracking, the tooltip insertion, the two diagnostic warnings |
| `src/config.rs` | the settings, the Prickle default file and its reader, text/legacy parsing |
| `src/logic.rs` | description-key lookup, level names, tooltip-line matching and insertion, reading enchantment components |
| `src/json.rs` | a small JSON reader (a wasm mod keeps its dependencies to the API) |
| `prepare-sdk.sh` | the checkout, the API patch and the build mirror, idempotently |
| `rust-toolchain.toml` | the toolchain the package records |
| `tools/host-keep.txt` | the host calls the mod makes; `build.sh` passes them to the build |
| `build.sh` | the build and the import guard |
| `tools/api-host-keep.patch` | the two build variables above, added to a checkout once |
| `tools/check_imports.py` | the guard: the calls in `src/`, `tools/host-keep.txt` and the wasm imports must agree |
| `tools/check-build.py` | the game binary must carry the calls and hooks the package names |
| `tools/check_lang.py` | the 27 language files: valid JSON, no duplicate key, the 184 keys of `en_us` in its order, placeholders, `en_ud` flipped and `en_gb` not a copy (CI runs it) |
| `tools/labels-long.json` | the merged labels of the test package, per locale |
| `tools/make_labels_variant.py` | writes the test package: the normal `.hmod` with only that label replaced |
| `tools/label_widths.py` | the label measurements: characters and estimated pixels, against 170 and 295 px |
| `assets/ench_desc/lang/` | the original's language files, complete in 27 locales, plus the descriptions and switch labels the port added |
| `icon.png` | the original's logo |
| `LICENSE`, `NOTICE.md` | licence and credit, both inside the package |
| `docs/BUILD.md` | this file: the build, its two variables and the label variant |
| `docs/TESTING.md` | the in-game recipe |
| `docs/PARITY.md` | the parity ledger: every original behaviour and how it was ported |
| `docs/API-REQUESTS.md` | the two upstream API requests behind ledger rows 12 and 26 |
| `docs/API-EVALUATION.md` | whether building against the target build's own SDK would work |
