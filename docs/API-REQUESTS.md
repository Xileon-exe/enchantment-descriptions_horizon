# Two API requests for Horizon

These are the two places where the port cannot reproduce the original mod because the
platform does not expose the data, recorded here as ledger rows 12 and 26. Both are
written to be filed upstream as they are. Neither has a local workaround in this
project, on purpose: a switch that changes nothing is worse than a stated limit.

---

## 1. Read an enchantment definition's `description`

**Ledger row 12.** `getDescription(Holder<Enchantment>, Identifier, int)` in the
original does two lookups. The first builds `enchantment.<namespace>.<path>.` and
tries `desc`, `description`, `info`, each plain and then with `.` + level, taking the
first key the language defines. When none of them exists it uses the **enchantment's
own `description` component**: if that component is translatable, its key + `.` becomes
the base and the same four keys are tried from there.

On Horizon's 0.2 API a mod cannot read that component:

```rust
// crates/horizon-mod-vocab/src/host/items.rs, today
pub struct EnchantmentInfo {
    pub id: String,      // registry name, "mymod:odd"
    pub max_level: u32,
    pub curse: bool,
}
```

`enchantments()` answers what a description needs except the text: a datapack or mod
enchantment whose `description` is a custom translatable key (rather than the
convention `enchantment.<namespace>.<path>`) gets no description at all, because the
port has no way to learn the key the game used to name it.

**Request.** One optional read, on the client, available wherever `enchantments()` is
(`ClientSetup` or later):

```rust
// either, added to EnchantmentInfo — cheapest, one field, no new call
pub description_key: Option<String>,   // the key of a translatable description

// or, if the component's text should stay opaque to the API
fn enchantment_description_key(&self, id: &Identifier) -> Option<String>;
```

The translatable **key** is what the original uses, not the resolved text: it appends
`.` and then `desc`/`description`/`info`, and translates each candidate, so a
pre-resolved string would not let the port tell "my key" from "a sibling key". A
non-translatable description (a literal component) is the rarer case; its text would be
enough, but the port only needs the key to reach parity.

Nothing else about `EnchantmentInfo` would change, and the extra field is `Option`, so
no existing mod breaks.

---

## 2. The enchanting table's offer clue

**Ledger row 26.** The original adds a description to the three offer buttons of the
enchanting table (`Sharpness . . . ?`). Horizon draws that line itself, inside the
client's station screen, from `container.enchant.clue` with the enchantment's full name
(`Component.translatable("container.enchant.clue", …)`), after the station built its
lines. Consequences for a mod:

- `screen_tooltip` fires for a mod's own screen only, so no hook receives that tooltip;
- there is no menu accessor: a client-side mod cannot read the offered enchantment ids
  and levels of the open enchanting table, which is what a description would be chosen
  from;
- there is no way to add a line to a vanilla screen's tooltip.

**Request, either shape.** The first is smaller for the game and enough for this mod;
the second is more general and would also serve other vanilla-station tooltips.

*a. A hook when a vanilla station builds a tooltip, with the lines mutable:*

```rust
// after the screen assembled its tooltip, before it draws it
fn screen_tooltip_build(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
    //  event.screen: ScreenId      ("minecraft:enchanting")
    //  event.menu: Option<MenuKey> (minecraft:enchantment)
    //  event.slot: Option<u32>     (the slot the tooltip is for, or the offer index)
    //  event.lines: &mut Vec<(Text, u32)>, the same shape item_tooltip hands out
}
```

*b. Or menu data, read-only:*

```rust
// the offer at index 0..3 of the open enchanting table, costs included
fn enchantment_offer(&self, index: u32) -> Option<EnchantmentOffer>;
pub struct EnchantmentOffer { pub enchantment: String, pub level: u32, pub cost: u32 }
```

With *(b)* alone a mod can choose the right description but still cannot put it into the
vanilla clue line, so *(a)* is the one that closes the row; *(b)* on its own would only
let a mod draw its own overlay, which is a different feature.

**Firing point.** After the game has translated `container.enchant.clue` for the offer
and before the screen draws it, once per offer, on the client. The mod only appends
`event.lines`, so a read-only hook with a mutable lines vector is enough — no
cancellation, no ordering guarantee beyond "after the game's own lines".

---

## What this project does instead, and will keep doing

- **Row 12:** nothing. The id-based lookup is the only base; an enchantment named by a
  custom description key shows no description, and the log says so once per
  enchantment (`no tooltip line reads …`).
- **Row 26:** nothing. The offer buttons stay uncovered; the items in the table's slots
  are ordinary item tooltips and do get descriptions.

Both are recorded in `docs/PARITY.md` with the same reasoning, and `docs/TESTING.md`
says what to expect in game.
