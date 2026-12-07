# Building the port

The project builds against a Horizon game checkout: `horizon-mod-api` is a path dependency on
`crates/horizon-mod-api`, so `cargo horizon-mod` uses that checkout's API and no downloaded SDK.
Every path below is from the mod's root.

```sh
# From the Horizon game checkout, with this project at mods/enchdesc:
cd mods/enchdesc
cargo test                     # the pure logic: keys, level names, line matching and insertion, config
./build.sh                     # target/horizon-mod/ench_desc.hmod, then the import guard
cargo horizon-mod check target/horizon-mod/ench_desc.hmod

./build.sh --check             # only the guard, on the last build
./build.sh --labels            # normal package + target/horizon-mod/ench_desc-0.3.1-labels.hmod
```

`build.sh` reads `tools/host-keep.txt` (one host call per line) into `HORIZON_MOD_API_HOST_KEEP`,
builds with `HORIZON_MOD_API_OWN_EXPORTS=1`, and runs `tools/check_imports.py` on the `.hmod` it
produced.

Both variables are the patch in `tools/api-host-keep.patch`, applied once to a fresh checkout's
`crates/horizon-mod-api`:

- `HORIZON_MOD_API_HOST_KEEP` (`build.rs`): a guest built from a checkout imports every host call
  of that checkout (1518 here), and a game of another build refuses the first name it lacks. With
  the variable set, the generated guest answers `unreachable!()` for every call not listed, so the
  wasm imports only what this mod uses; the list is `tools/host-keep.txt`, the six names above. Every
  host call the mod makes must be on it: `Registrar::register_setting` carries the Options > Mods
  switch, and a list without it answered that call with `unreachable!()`, so the mod trapped at
  load, not one call later. A call pruned this way leaves no import behind, so the build cannot
  notice a name missing from the list; `tools/check_imports.py` does. It reads the calls `src/`
  makes on `host` and `registrar`, requires `tools/host-keep.txt` to name exactly those, and requires
  the wasm's `horizon` imports to be exactly those plus the `host`/`host_reply` transport. The
  build itself still fails when the rewrite cannot keep its promises: a listed call sharing its
  method with a pruned one (the whole body goes, and the mod would trap where it called it), or a
  call the list does not name that survives the rewrite.
- `HORIZON_MOD_API_OWN_EXPORTS` (that crate's `build.rs` and `src/wire/wire_guest.rs`): the guest answers the
  loader's `CALLS` question with the checkout's whole call table, which marks every hook of the
  checkout as one the mod implements. A game build without one of those hooks then refuses the mod
  over that name, even though the mod never implements it. With the variable set, the answer keeps
  every import and only the exports of the hooks in the mod's own `Hooks` impl.

Rebuild for the game's own build when you have that source; then neither variable is needed.

Building elsewhere: copy the project next to a Horizon checkout and point the dependency at it
(`horizon-mod-api = { path = ".../crates/horizon-mod-api" }`), or fetch the release SDK with
`cargo horizon-mod new --template wasm --horizon <build sha>` and move `src/`, `assets/`, `icon.png`
and the manifest fields into it.

The shipped `.hmod` (version 0.3.1, mod id `ench_desc`) was built this way against the checkout at `2e7d2c6` with Rust
`1.99.1`. Horizon links wasm imports by name, so a mod built for one build only loads on a game
carrying the calls it names; the reduced surface here is what lets it load on a nearby build
(`f1bb66f`, Nightly 2026-11-22) whose API still has those six calls and the seven hooks the mod
implements, but no longer has hooks the checkout gained since (for example
`entity_enter_love_mode_pre`, which the mod never answers).

## The label variant (test package)

The client's mod page draws no tooltip for toggles and choices (only sliders get one), so this
package tests the fallback: short label, em dash, four-to-five word explanation in one string.
`ENCHDESC_SETTING_LABELS` is the switch, `short` by default; `--labels` (or
`ENCHDESC_SETTING_LABELS=long ./build.sh`) writes the second package. The normal package and the
language sources stay as they are.

```sh
./build.sh --labels                         # both packages
ENCHDESC_SETTING_LABELS=long ./build.sh     # the same switch, from the environment
```

The variant is packaging only: `tools/make_labels_variant.py` copies the normal `.hmod` and
replaces exactly one value per language file — `enchdesc.setting.enabled` — with the string in
`tools/labels-long.json`. The wasm, the manifest (same id `ench_desc`, so it replaces the normal
install) and the other entries are byte-identical, so both packages carry the same wasm sha512.

To test: remove or rename `ench_desc-0.3.1.hmod` in `horizon-mods/`, put
`ench_desc-0.3.1-labels.hmod` there, restart the game. The id is the same, so the config file and
the saved setting values are kept. To go back, restore `ench_desc-0.3.1.hmod` and remove the
variant: never leave both in `horizon-mods/`, they are one mod.

`python tools/label_widths.py` prints each merged label's character count and its estimated width
at GUI scale 1 from the client's glyph advances (6 px Latin/Cyrillic, 9 px CJK/Indic, 9 px em
dash), alone and with the value the row appends. The setting row is a 310 px button and the label
is clipped to its widget, so ~295 px is where the client really cuts; 170 px is the width the
player reported. At 170 px no merged label with a four-word explanation fits: the longest here is
285 px with its value (`es_es`, `enabled`).

## Installing

1. Build (or take the shipped `ench_desc-0.3.1.hmod`).
2. Put it in the instance's `horizon-mods/` folder.
3. Restart the whole game (mods are read at start).
4. The config file appears at `config/ench_desc.json` on first run (the file is named after the
   mod id, as Horizon requires). Its options are the original's:
   `enabled` (also a switch on the mod's page), `only_on_books`, `only_in_enchanting_table`,
   `prefix`, `suffix`, `style`. The original's `require_keybind`, `activate_text` and
   `display_activate_text` are gone; a file that still has them reads fine, they are ignored.

## Layout

| Path | What |
|---|---|
| `src/lib.rs` | the hooks: the Options > Mods switches, config registration, screen tracking, the tooltip insertion |
| `src/config.rs` | the settings, the Prickle default file and its reader, text/legacy parsing |
| `src/logic.rs` | description-key lookup, level names, tooltip-line matching and insertion, reading enchantment components |
| `src/json.rs` | a small JSON reader (a wasm mod keeps its dependencies to the API) |
| `tools/host-keep.txt` | the host calls the mod makes; `build.sh` passes them to the build |
| `build.sh` | the build and the import guard |
| `tools/api-host-keep.patch` | the two build variables above, added to a checkout once |
| `tools/check_imports.py` | the guard: the calls in `src/`, `tools/host-keep.txt` and the wasm imports must agree |
| `tools/labels-long.json` | the merged labels of the test package, per locale |
| `tools/make_labels_variant.py` | writes the test package: the normal `.hmod` with only that label replaced |
| `tools/label_widths.py` | the label measurements: characters and estimated pixels, against 170 and 295 px |
| `assets/ench_desc/lang/` | the original's 25 language files, plus the French `lunge` description, and the switch's two labels in every locale (a test keeps the set of setting keys equal in all 25) |
| `icon.png` | the original's logo |
| `NOTICE.md` | licence and credit |
| `docs/BUILD.md` | this file: the build, its two variables and the label variant |
| `docs/PARITY.md` | the parity ledger: every original behaviour and how it was ported |
