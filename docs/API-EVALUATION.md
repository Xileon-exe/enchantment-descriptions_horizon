# Would building against the target build's own SDK work?

The question: the package is built from a checkout at `2e7d2c6` and loads on the game
build `f1bb66f` (Nightly 2026-11-22) because the build keeps only the host calls and
hooks this mod uses. Building instead against the SDK pinned to the **target** build —
`cargo horizon-mod new --template wasm --horizon f1bb66f` — would remove that
reduction and the two build variables with it. Does that SDK expose everything this mod
uses: `SettingSpec` / `register_setting`, and the seven hooks?

**This is an evaluation only. Nothing was switched over**, and the working build chain
(`prepare-sdk.sh` at `2e7d2c6`, `HORIZON_MOD_API_HOST_KEEP`,
`HORIZON_MOD_API_OWN_EXPORTS`) is untouched.

## What could be read here

| Question | Answer | How it was established |
|---|---|---|
| Does `2e7d2c6`'s API have `SettingSpec::toggle` and `Registrar::register_setting`? | yes | `crates/horizon-mod-api/src/parts/settings.rs` implements `register_setting`; `SettingSpec::toggle(key, label, default)` is what the port calls, and this package is built from that API. |
| Does it have `Host::item_key`? | yes | `crates/horizon-mod-vocab/src/host/keys.rs` declares it in `KeysHost`; the built wasm imports `Host::item_key#645dc511826c9fa3`. |
| Are the seven hooks in that API? | yes | `Hooks` describes them; the guest answers exactly those seven. |
| Is `f1bb66f`'s API source available to compare? | **no** | The checkout here is a partial clone at `2e7d2c6` whose promisor remote (`horizon-rust/horizon`) no longer resolves, so `f1bb66f` is not in the object store: `git cat-file` and `cargo horizon-mod sdk diff` both fail on it. |
| Is a `f1bb66f` game binary available to search? | **no** | No `horizon-client.exe` on this machine. `tools/check-build.py` is the check that needs one. |

So the direct comparison could not be run. What follows is what the recorded
measurements of that binary support, and what they do not.

## What the measurements of `f1bb66f` support

From the parity ledger's earlier session, when the game binary was at hand:

- All seven hook names (`register`, `item_tooltip`, `screen_opening`,
  `screen_init_post`, `register_configs`, `config_loading`, `config_reloading`) occur in
  `horizon-client.exe` of that build; `entity_enter_love_mode_pre`, the hook the first
  build was refused over, occurs there not at all. The target build's hook set is a
  **subset** of `2e7d2c6`'s, so building for it exposes at most what this mod answers.
- `Hooks::item_tooltip` recorded the same layout hash (`24b863dd…`) in that binary and in
  `Appleskin-1.1.0.hmod`, which it loads: the hook's contract did not change between the
  two builds.
- `ClientHost::setting_bool#2fa32581056a8165` is byte for byte the import `zoom.hmod`,
  `Appleskin-1.1.0.hmod` and `TotemCounter-0.2.0.hmod` carry and that build loads, and
  `Hooks::register` is a hook `zoom.hmod` answers there.

## The answer, split by how well it holds

**Yes for `SettingSpec` / `register_setting`** — as an inference, not a reading.
`zoom.hmod` registers a settings row and that binary shows it, so the SDK it was built
against had the setting types and the registrar call. A setting cannot exist on this
API without them. But this is an inference from a third-party package's behaviour, not
a reading of `f1bb66f`'s source.

**Yes for the seven hooks** — measured directly in the binary, name by name.

**Yes for `translate`, `text_string`, `enchantments`, `setting_bool`,
`observed_screen_id`** — three of them carry the hashes other loaded mods already use on
that build; the other two are ordinary client reads whose hooks are present.

**Unknown for `Host::item_key`** — the one call added in this release. None of the three
mods measured on `f1bb66f` reads an item key, so nothing recorded says the name is there.
The loader matches a host call by name (`crates/horizon-mod-wasm/src/calls.rs` strips the
`#hash`), so if that build lacks `Host::item_key` the mod is refused at load. This is
the single fact that must be measured before any switch.

## If it is ever done

1. Run `tools/check-build.py --exe <f1bb66f binary> <package>`; it searches the binary
   for exactly these seven call names and seven hooks, so it answers this question
   without any of the guesswork above.
2. Only then create the project with `cargo horizon-mod new --template wasm --horizon
   f1bb66f` and compare: that SDK's `SettingSpec`, `Registrar`, `Hooks`, and the
   `Host::item_key` declaration. `cargo horizon-mod fits` reports what a package
   declares, but a package built this way declares nothing, so it is the API reading
   that decides.
3. Expect the resulting wasm to import the whole surface of that build; the two
   `HORIZON_MOD_API_*` variables and `tools/api-host-keep.patch` then go away, and the
   import guard still runs — it is what makes the swap safe to make.

**Recommendation:** do not switch. The current chain is verified end to end
(`prepare-sdk.sh` at a pinned commit, the patch, the reduced surface, the guard), while
the switch would trade a measured build for an unmeasured one, and the only thing it
would buy is dropping two environment variables.
