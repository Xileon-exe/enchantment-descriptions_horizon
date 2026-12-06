//! The original's lookup rules, kept apart from the game so they can be tested: how an
//! enchantment's description key is found, what an enchantment's tooltip line reads, and which
//! line a description follows.

use crate::config::KEY_TYPES;
use mod_api::{Compound, Tag, Text};

/// The namespace and path of an identifier, `minecraft` for a bare path.
pub fn split_id(id: &str) -> (&str, &str) {
    match id.split_once(':') {
        Some((namespace, path)) => (namespace, path),
        None => ("minecraft", id),
    }
}

/// `"enchantment." + id.getNamespace() + "." + id.getPath() + "."` — the base a description key
/// is built from.
pub fn base_key(id: &str) -> String {
    let (namespace, path) = split_id(id);
    format!("enchantment.{namespace}.{path}.")
}

/// The keys `getDescription(baseKey, level)` tries, in order: each key type, plain then with the
/// level. The first the language defines is the description's key.
pub fn description_key(base: &str, level: u32, has: impl Fn(&str) -> bool) -> Option<String> {
    for key_type in KEY_TYPES {
        let key = format!("{base}{key_type}");
        if has(&key) {
            return Some(key);
        }
        let key = format!("{base}{key_type}.{level}");
        if has(&key) {
            return Some(key);
        }
    }
    None
}

/// `level_name`: the roman numeral for I to X, the number past that.
pub fn level_name(level: u32) -> String {
    const NAMES: [&str; 10] = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X"];
    NAMES
        .get(level.wrapping_sub(1) as usize)
        .map_or_else(|| level.to_string(), |name| (*name).to_owned())
}

/// `Enchantment.getFullname`'s level suffix, as the game appends it: `enchantment.level.N` from the
/// language, else the roman numeral (the number past X).
pub fn level_suffix(level: u32, translate: impl Fn(&str) -> Option<String>) -> String {
    let key = format!("enchantment.level.{level}");
    translate(&key).unwrap_or_else(|| level_name(level))
}

/// The strings an enchantment's tooltip line can read, before its description: its name and, when
/// the level is shown, the roman or the numeric level. The game's `numeric_enchants` tweak picks
/// the numeric form, so both are accepted.
pub fn line_names(
    id: &str,
    level: u32,
    max_level: u32,
    translate: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    let (namespace, path) = split_id(id);
    let name_key = format!("enchantment.{namespace}.{path}");
    // The game falls back to the definition's own description text, which a mod cannot read; the
    // key itself is the closest stand-in and matches no line rather than the wrong one.
    let name = translate(&name_key).unwrap_or(name_key);
    if level == 1 && max_level == 1 {
        return vec![name];
    }
    let roman = format!("{name} {}", level_suffix(level, &translate));
    let numeric = format!("{name} {level}");
    if roman == numeric {
        vec![roman]
    } else {
        vec![roman, numeric]
    }
}

/// The enchantments a stack's component patch holds, `stored_enchantments` before
/// `enchantments` as the game lists an enchanted book's own enchantments, and whether the stored
/// ones are among them (an item only an enchanted book carries).
pub fn component_enchantments(patch: &Compound) -> (Vec<(String, u32)>, bool) {
    let mut found = Vec::new();
    let mut stored = false;
    for wanted in ["minecraft:stored_enchantments", "minecraft:enchantments"] {
        if let Some((_, tag)) = patch.iter().find(|(id, _)| id.to_string_lossy() == wanted) {
            found.extend(enchantments(tag));
            stored |= wanted == "minecraft:stored_enchantments";
        }
    }
    (found, stored)
}

/// The enchantments a `minecraft:enchantments` or `minecraft:stored_enchantments` component holds,
/// as (id, level), in the order the compound stores them.
pub fn enchantments(tag: &Tag) -> Vec<(String, u32)> {
    let Tag::Compound(entries) = tag else {
        return Vec::new();
    };
    let mut found = Vec::new();
    for (id, level) in entries {
        let level = match level {
            Tag::Int(level) => *level,
            Tag::Short(level) => *level as i32,
            Tag::Byte(level) => *level as i32,
            _ => continue,
        };
        if level <= 0 {
            continue;
        }
        found.push((id.to_string_lossy(), level as u32));
    }
    found
}

/// One enchantment's description line, and the tooltip texts its own line can read.
pub struct Description {
    pub candidates: Vec<String>,
    pub text: Text,
}

/// `MixinItemEnchants`: each description right after its own enchantment line.
///
/// `plain` is the rendered text of `lines`, in the same order. A description is used once, on the
/// first line whose text is one of its candidates that no earlier description took, so two
/// enchantments sharing a name keep their own order. The lines keep their order and their levels;
/// a description is added with `u32::MAX` as its level, like the activation notice.
pub fn insert_descriptions(
    lines: Vec<(Text, u32)>,
    plain: &[String],
    descriptions: &[Description],
) -> Vec<(Text, u32)> {
    let mut used = vec![false; descriptions.len()];
    let mut out = Vec::with_capacity(lines.len() + descriptions.len());
    for (line, plain) in lines.into_iter().zip(plain) {
        out.push(line);
        let found = descriptions
            .iter()
            .enumerate()
            .find(|(position, description)| {
                !used[*position] && description.candidates.iter().any(|name| name == plain)
            });
        if let Some((position, description)) = found {
            used[position] = true;
            out.push((description.text.clone(), u32::MAX));
        }
    }
    out
}

/// Whether the activation notice is shown: the config file's `display_activate_text` and the
/// mod's switch in Options > Mods, either one off hiding it. A missing switch (`None`) is its
/// default, on, so a config file alone still decides.
pub fn show_activation(config: bool, setting: Option<bool>) -> bool {
    config && setting != Some(false)
}

/// `MixinItemStack.afterEnchantmentTooltips`: while the keybind is required and not held, the
/// notice asking for it ends the tooltip, after every other line, and no description is added.
/// With the notice switched off the tooltip is left as it is; the descriptions stay behind the
/// keybind.
pub fn with_activation_notice(
    lines: Vec<(Text, u32)>,
    show: bool,
    text: &Text,
) -> Vec<(Text, u32)> {
    let mut lines = lines;
    if show {
        lines.push((text.clone(), u32::MAX));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(keys: &'static [&'static str]) -> impl Fn(&str) -> bool {
        move |key| keys.contains(&key)
    }

    #[test]
    fn the_base_key_uses_the_namespace_and_path() {
        assert_eq!(
            base_key("minecraft:sharpness"),
            "enchantment.minecraft.sharpness."
        );
        assert_eq!(base_key("mymod:odd/path"), "enchantment.mymod.odd/path.");
    }

    #[test]
    fn the_plain_key_wins_over_the_level_key() {
        let key = description_key(
            "enchantment.minecraft.sharpness.",
            2,
            known(&[
                "enchantment.minecraft.sharpness.description.2",
                "enchantment.minecraft.sharpness.desc",
            ]),
        );
        assert_eq!(key.as_deref(), Some("enchantment.minecraft.sharpness.desc"));
    }

    #[test]
    fn each_key_type_is_tried_in_order() {
        let key = description_key(
            "enchantment.minecraft.sharpness.",
            2,
            known(&["enchantment.minecraft.sharpness.info"]),
        );
        assert_eq!(key.as_deref(), Some("enchantment.minecraft.sharpness.info"));

        let key = description_key(
            "enchantment.minecraft.sharpness.",
            3,
            known(&["enchantment.minecraft.sharpness.desc.3"]),
        );
        assert_eq!(
            key.as_deref(),
            Some("enchantment.minecraft.sharpness.desc.3")
        );
    }

    #[test]
    fn a_missing_description_is_none() {
        assert_eq!(
            description_key("enchantment.minecraft.sharpness.", 1, known(&[])),
            None
        );
    }

    #[test]
    fn level_names_follow_the_games_table() {
        assert_eq!(level_name(1), "I");
        assert_eq!(level_name(5), "V");
        assert_eq!(level_name(10), "X");
        assert_eq!(level_name(11), "11");
    }

    #[test]
    fn a_line_carries_the_level_only_when_it_is_shown() {
        let translate = |key: &str| match key {
            "enchantment.minecraft.mending" => Some("Mending".to_owned()),
            "enchantment.minecraft.sharpness" => Some("Sharpness".to_owned()),
            "enchantment.level.3" => Some("III".to_owned()),
            _ => None,
        };
        assert_eq!(
            line_names("minecraft:mending", 1, 1, translate),
            ["Mending"]
        );
        assert_eq!(
            line_names("minecraft:sharpness", 3, 5, translate),
            ["Sharpness III", "Sharpness 3"]
        );
    }

    fn line(text: &str) -> (Text, u32) {
        (Text::literal(text), u32::MAX)
    }

    fn plain(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|text| (*text).to_owned()).collect()
    }

    fn description(text: &str, candidates: &[&str]) -> Description {
        Description {
            candidates: candidates.iter().map(|name| (*name).to_owned()).collect(),
            text: Text::literal(text),
        }
    }

    fn levels(entries: &[(&str, i32)]) -> Tag {
        let mut compound = Compound::new();
        for (id, level) in entries {
            compound.insert((*id).into(), Tag::Int(*level));
        }
        Tag::Compound(compound)
    }

    #[test]
    fn a_description_follows_its_own_line() {
        let lines = vec![
            line("Diamond Sword"),
            line("Sharpness III"),
            line("Unbreaking II"),
        ];
        let names = plain(&["Diamond Sword", "Sharpness III", "Unbreaking II"]);
        let out = insert_descriptions(
            lines,
            &names,
            &[description("sharp", &["Sharpness III", "Sharpness 3"])],
        );
        assert_eq!(
            out,
            [
                line("Diamond Sword"),
                line("Sharpness III"),
                line("sharp"),
                line("Unbreaking II"),
            ]
        );
    }

    #[test]
    fn with_shift_held_every_line_gets_its_description_and_no_notice() {
        let lines = vec![line("Sharpness III"), line("Unbreaking II")];
        let names = plain(&["Sharpness III", "Unbreaking II"]);
        let out = insert_descriptions(
            lines,
            &names,
            &[
                description("sharp", &["Sharpness III"]),
                description("unbreaking", &["Unbreaking II"]),
            ],
        );
        assert_eq!(
            out,
            [
                line("Sharpness III"),
                line("sharp"),
                line("Unbreaking II"),
                line("unbreaking"),
            ]
        );
    }

    #[test]
    fn a_name_no_line_reads_inserts_nothing() {
        let lines = vec![line("Diamond Sword"), line("Mending")];
        let names = plain(&["Diamond Sword", "Mending"]);
        let out = insert_descriptions(
            lines.clone(),
            &names,
            &[description("sharp", &["Sharpness III"])],
        );
        assert_eq!(out, lines);
    }

    #[test]
    fn two_enchantments_sharing_a_name_each_get_their_own_description() {
        let lines = vec![line("Vanishing Curse"), line("Vanishing Curse")];
        let names = plain(&["Vanishing Curse", "Vanishing Curse"]);
        let out = insert_descriptions(
            lines,
            &names,
            &[
                description("first", &["Vanishing Curse"]),
                description("second", &["Vanishing Curse"]),
            ],
        );
        assert_eq!(
            out,
            [
                line("Vanishing Curse"),
                line("first"),
                line("Vanishing Curse"),
                line("second"),
            ]
        );
    }

    #[test]
    fn the_activation_line_stays_last_when_shift_is_not_held() {
        let notice = "Hold <Shift> for details";
        let lines = vec![line("Sharpness III"), line(notice)];
        let names = plain(&["Sharpness III", notice]);
        let out = insert_descriptions(lines, &names, &[description("sharp", &["Sharpness III"])]);
        assert_eq!(out, [line("Sharpness III"), line("sharp"), line(notice)]);
    }

    #[test]
    fn a_level_suffix_that_reads_numeric_leaves_one_candidate() {
        let translate = |key: &str| match key {
            "enchantment.minecraft.sharpness" => Some("Sharpness".to_owned()),
            "enchantment.level.3" => Some("3".to_owned()),
            _ => None,
        };
        assert_eq!(
            line_names("minecraft:sharpness", 3, 5, translate),
            ["Sharpness 3"]
        );
    }

    #[test]
    fn the_activation_line_ends_the_tooltip_when_it_is_shown() {
        let notice = Text::literal("Hold shift to view enchantment descriptions.");
        let out = with_activation_notice(
            vec![line("Diamond Sword"), line("Sharpness III")],
            true,
            &notice,
        );
        assert_eq!(out.len(), 3);
        assert_eq!(out[0], line("Diamond Sword"));
        assert_eq!(out[1], line("Sharpness III"));
        assert_eq!(out.last(), Some(&(notice, u32::MAX)));
    }

    #[test]
    fn switching_the_activation_line_off_leaves_every_line_as_it_is() {
        let notice = Text::literal("Hold shift to view enchantment descriptions.");
        let lines = vec![line("Diamond Sword"), line("Sharpness III")];
        assert_eq!(with_activation_notice(lines.clone(), false, &notice), lines);
        assert!(with_activation_notice(Vec::new(), false, &notice).is_empty());
    }

    #[test]
    fn the_two_switches_both_have_to_be_on_and_a_missing_switch_is_on() {
        assert!(show_activation(true, None));
        assert!(show_activation(true, Some(true)));
        assert!(!show_activation(true, Some(false)));
        assert!(!show_activation(false, None));
        assert!(!show_activation(false, Some(true)));
    }

    #[test]
    fn a_plain_item_has_enchantments_but_no_stored_ones() {
        let mut patch = Compound::new();
        patch.insert(
            "minecraft:enchantments".into(),
            levels(&[("minecraft:sharpness", 3)]),
        );
        assert_eq!(
            component_enchantments(&patch),
            (vec![("minecraft:sharpness".to_owned(), 3)], false)
        );
    }

    #[test]
    fn a_book_carries_its_stored_enchantments_first() {
        let mut patch = Compound::new();
        patch.insert(
            "minecraft:enchantments".into(),
            levels(&[("minecraft:sharpness", 3)]),
        );
        patch.insert(
            "minecraft:stored_enchantments".into(),
            levels(&[("minecraft:mending", 1)]),
        );
        assert_eq!(
            component_enchantments(&patch),
            (
                vec![
                    ("minecraft:mending".to_owned(), 1),
                    ("minecraft:sharpness".to_owned(), 3),
                ],
                true
            )
        );
    }

    #[test]
    fn a_patch_without_those_components_has_no_enchantments() {
        assert_eq!(
            component_enchantments(&Compound::new()),
            (Vec::new(), false)
        );
    }

    #[test]
    fn enchantments_read_from_the_component() {
        let mut compound = mod_api::Compound::new();
        compound.insert("minecraft:sharpness".into(), Tag::Int(3));
        compound.insert("minecraft:mending".into(), Tag::Int(1));
        compound.insert("minecraft:zero".into(), Tag::Int(0));
        let found = enchantments(&Tag::Compound(compound));
        assert_eq!(
            found,
            [
                ("minecraft:mending".to_owned(), 1),
                ("minecraft:sharpness".to_owned(), 3),
            ]
        );
    }
}
