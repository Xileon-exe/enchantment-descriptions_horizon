//! The mod's settings and its Prickle config file.
//!
//! The original keeps a `Config` class whose fields Prickle writes to `config/enchdesc.json`: every
//! property is `{"//": comment, "//default": value, "value": value}`. This module holds that
//! file's text under the port's own name, and reads a file back the same way.

use crate::json::{self, Json};
use mod_api::Text;
use mod_api::text::TextStyle;

/// The keys whose presence a description is looked up under, in this order (`KEY_TYPES`).
pub const KEY_TYPES: [&str; 3] = ["desc", "description", "info"];

/// `ChatFormatting.DARK_GRAY`, the default style's colour.
pub const DARK_GRAY: &str = "dark_gray";

/// A text style, as the original's `Style` field holds it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub color: Option<String>,
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underlined: Option<bool>,
    pub strikethrough: Option<bool>,
    pub obfuscated: Option<bool>,
    pub font: Option<String>,
}

impl Style {
    /// `Style.EMPTY.withColor(ChatFormatting.DARK_GRAY)`.
    pub fn dark_gray() -> Self {
        Self {
            color: Some(DARK_GRAY.to_owned()),
            ..Self::default()
        }
    }

    /// The API style this one applies to a component root.
    pub fn to_api(&self) -> TextStyle {
        let mut style = TextStyle::default();
        style.color = self.color.clone();
        style.bold = self.bold;
        style.italic = self.italic;
        style.underlined = self.underlined;
        style.strikethrough = self.strikethrough;
        style.obfuscated = self.obfuscated;
        style.font = self.font.clone();
        style
    }
}

/// The mod's settings, one field per `Config` field of the original.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub enabled: bool,
    pub only_on_books: bool,
    pub only_in_enchanting_table: bool,
    pub prefix: Text,
    pub suffix: Text,
    pub style: Style,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            enabled: true,
            only_on_books: false,
            only_in_enchanting_table: false,
            prefix: Text::literal(""),
            suffix: Text::literal(""),
            style: Style::dark_gray(),
        }
    }
}

/// `ComponentUtils.mergeStyles`: the component with `style` set on its root, its children unchanged.
pub fn styled(text: Text, style: &Style) -> Text {
    text.with_style(style.to_api())
}

/// The file `config/ench_desc.json`, as Prickle writes a missing one.
pub const DEFAULT_TEXT: &str = r#"{
  "enabled": {
    "//": "Determines if the mod and its features are enabled.",
    "//default": true,
    "value": true
  },
  "only_on_books": {
    "//": "When enabled, descriptions will only be displayed when looking at an enchanted book.",
    "//default": false,
    "value": false
  },
  "only_in_enchanting_table": {
    "//": "When enabled, descriptions will only be displayed when inside the enchanting table GUI.",
    "//default": false,
    "value": false
  },
  "prefix": {
    "//": "Text that will be added to the start of each description. This can be used to add indents and other decorators.",
    "//default": "",
    "value": ""
  },
  "suffix": {
    "//": "Text that will be added to the end of each description.",
    "//default": "",
    "value": ""
  },
  "style": {
    "//": "The style of the description text. This controls the color, format, font, and other visual properties of the description.",
    "//default": {
      "color": "dark_gray"
    },
    "value": {
      "color": "dark_gray"
    }
  }
}"#;

/// Read a config file.
///
/// The error is returned rather than swallowed so the caller can log it: a file that does not
/// parse as a Prickle object still keeps every default, as the original keeps its defaults when
/// Gson refuses the file, but a silent fallback makes a broken edit impossible to diagnose.
pub fn parse(text: &str) -> Result<Config, String> {
    let mut config = Config::default();
    let root = json::parse(text)?;
    if root.as_obj().is_none() {
        return Err("the file is not a JSON object".to_owned());
    }
    let value = |key: &str| -> Option<&Json> {
        let entry = root.get(key)?;
        // A Prickle property wraps its value; a plain property is read as it is.
        Some(entry.get("value").unwrap_or(entry))
    };
    if let Some(enabled) = value("enabled").and_then(Json::as_bool) {
        config.enabled = enabled;
    }
    if let Some(only_on_books) = value("only_on_books").and_then(Json::as_bool) {
        config.only_on_books = only_on_books;
    }
    if let Some(only_in_enchanting_table) =
        value("only_in_enchanting_table").and_then(Json::as_bool)
    {
        config.only_in_enchanting_table = only_in_enchanting_table;
    }
    if let Some(prefix) = value("prefix") {
        config.prefix = text_from_json(prefix);
    }
    if let Some(suffix) = value("suffix") {
        config.suffix = text_from_json(suffix);
    }
    if let Some(style) = value("style") {
        config.style = style_from_json(style);
    }
    Ok(config)
}

/// A component as JSON: a string (legacy codes), or an object with `text`/`translate` and `extra`.
pub fn text_from_json(value: &Json) -> Text {
    match value {
        Json::Str(text) => legacy(text),
        Json::Arr(entries) => {
            // An array is a component list: its entries are siblings under an empty root.
            let mut root = Text::literal("");
            for entry in entries {
                root = root.append(text_from_json(entry));
            }
            root
        }
        Json::Obj(_) => {
            let style = style_from_json(value);
            let mut text = if let Some(text) = value.get("text").and_then(Json::as_str) {
                Text::literal(text)
            } else if let Some(key) = value.get("translate").and_then(Json::as_str) {
                let arguments = value
                    .get("with")
                    .and_then(Json::as_arr)
                    .map(|args| args.iter().map(text_from_json).collect())
                    .unwrap_or_default();
                Text::translate(key, arguments)
            } else {
                Text::literal("")
            };
            // A component's own style is applied before its children inherit it.
            text.style = style.to_api();
            for child in value
                .get("extra")
                .and_then(Json::as_arr)
                .unwrap_or_default()
            {
                text = text.append(text_from_json(child));
            }
            text
        }
        Json::Bool(_) | Json::Num(_) | Json::Null => Text::literal(""),
    }
}

/// The style fields of a component or of a bare `Style` object.
pub fn style_from_json(value: &Json) -> Style {
    let mut style = Style::default();
    if let Some(color) = value.get("color").and_then(Json::as_str) {
        style.color = Some(color.to_owned());
    }
    if let Some(font) = value.get("font").and_then(Json::as_str) {
        style.font = Some(font.to_owned());
    }
    for (key, field) in [
        ("bold", &mut style.bold),
        ("italic", &mut style.italic),
        ("underlined", &mut style.underlined),
        ("strikethrough", &mut style.strikethrough),
        ("obfuscated", &mut style.obfuscated),
    ] {
        if let Some(flag) = value.get(key).and_then(Json::as_bool) {
            *field = Some(flag);
        }
    }
    style
}

/// `Text::legacy` as the game reads it: `§` codes, a colour resetting the decorations and `§r`
/// resetting everything. An unknown code is dropped, as `Style.applyLegacyFormat` drops it.
pub fn legacy(text: &str) -> Text {
    if !text.contains('§') {
        return Text::literal(text);
    }
    let mut root = Text::literal("");
    let mut style = Style::default();
    let mut plain = String::new();
    let mut chars = text.chars();
    let flush = |plain: &mut String, style: &Style, root: Text| -> Text {
        if plain.is_empty() {
            root
        } else {
            root.append(styled(Text::literal(std::mem::take(plain)), style))
        }
    };
    while let Some(character) = chars.next() {
        if character != '§' {
            plain.push(character);
            continue;
        }
        let Some(code) = chars.next() else {
            break;
        };
        root = flush(&mut plain, &style, root);
        match code.to_ascii_lowercase() {
            '0'..='9' | 'a'..='f' => {
                style = Style {
                    color: Some(color_name(code).to_owned()),
                    ..Style::default()
                };
            }
            'k' => style.obfuscated = Some(true),
            'l' => style.bold = Some(true),
            'm' => style.strikethrough = Some(true),
            'n' => style.underlined = Some(true),
            'o' => style.italic = Some(true),
            'r' => style = Style::default(),
            _ => {}
        }
    }
    flush(&mut plain, &style, root)
}

/// `ChatFormatting`'s colour names.
fn color_name(code: char) -> &'static str {
    match code.to_ascii_lowercase() {
        '0' => "black",
        '1' => "dark_blue",
        '2' => "dark_green",
        '3' => "dark_aqua",
        '4' => "dark_red",
        '5' => "dark_purple",
        '6' => "gold",
        '7' => "gray",
        '8' => "dark_gray",
        '9' => "blue",
        'a' => "green",
        'b' => "aqua",
        'c' => "red",
        'd' => "light_purple",
        'e' => "yellow",
        _ => "white",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_file_reads_back_as_the_defaults() {
        assert_eq!(parse(DEFAULT_TEXT).unwrap(), Config::default());
    }

    #[test]
    fn a_value_wins_over_the_default() {
        let config = parse(r#"{"only_on_books": {"//default": false, "value": true}}"#).unwrap();
        assert!(config.only_on_books);
        assert!(config.enabled);
    }

    /// A file the reader refuses keeps the defaults at the call site, and says why so the fallback
    /// is not silent.
    #[test]
    fn a_broken_file_is_an_error_the_caller_logs() {
        assert!(parse("{ nope").is_err());
        assert_eq!(
            parse("[]").unwrap_err(),
            "the file is not a JSON object".to_owned()
        );
    }

    /// A file written by 0.3.0 carries the removed Shift option: `require_keybind`,
    /// `activate_text` and `display_activate_text`. Reading it back must not fail or move a
    /// setting; the keys are simply not read.
    #[test]
    fn a_file_with_the_removed_shift_option_reads_as_the_defaults() {
        let old = r#"{
          "enabled": {"//default": true, "value": true},
          "require_keybind": {"//default": false, "value": true},
          "activate_text": {"//default": {"translate": "enchdesc.activate.message", "color": "dark_gray"},
                            "value": {"translate": "enchdesc.activate.message", "color": "dark_gray"}},
          "display_activate_text": {"//default": true, "value": false}
        }"#;
        assert_eq!(parse(old).unwrap(), Config::default());
    }

    /// The 25 language files, by locale id, as the game loads them.
    fn language_files() -> Vec<(String, String)> {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("ench_desc")
            .join("lang");
        let mut found = Vec::new();
        for entry in std::fs::read_dir(&folder).expect("the language folder") {
            let path = entry.expect("a language file").path();
            if path.extension().and_then(|extension| extension.to_str()) != Some("json") {
                continue;
            }
            let locale = path
                .file_stem()
                .and_then(|stem| stem.to_str())
                .expect("a locale id")
                .to_owned();
            found.push((
                locale,
                std::fs::read_to_string(&path).expect("a readable language file"),
            ));
        }
        found.sort();
        assert_eq!(found.len(), 25, "one language file per locale");
        found
    }

    /// The setting keys (`enchdesc.setting.…`) a language file defines, sorted.
    fn setting_keys(text: &str) -> Vec<String> {
        let file = json::parse(text).expect("a language file is valid JSON");
        let entries = file.as_obj().expect("a language file is an object");
        let mut keys: Vec<String> = entries
            .iter()
            .map(|(key, _)| key.clone())
            .filter(|key| key.starts_with("enchdesc.setting."))
            .collect();
        keys.sort();
        keys
    }

    /// Every locale names every setting the mod registers, and nothing else. The game falls back
    /// to `en_us` for a key a language file lacks, so a hole here is an Options > Mods page that
    /// reads English in that language. The two keys are the one toggle `register` declares.
    #[test]
    fn every_locale_defines_the_same_setting_keys() {
        let expected = [
            "enchdesc.setting.enabled",
            "enchdesc.setting.enabled.tooltip",
        ]
        .map(str::to_owned);
        for (locale, text) in language_files() {
            assert_eq!(
                setting_keys(&text),
                expected,
                "{locale} defines exactly the two setting keys"
            );
        }
    }

    #[test]
    fn components_read_text_translation_and_style() {
        let text = text_from_json(&json::parse(r#"{"text": "a", "color": "red"}"#).unwrap());
        assert_eq!(text.style.color.as_deref(), Some("red"));
        let translated =
            text_from_json(&json::parse(r#"{"translate": "k", "with": ["x"]}"#).unwrap());
        match &translated.content {
            mod_api::text::TextContent::Translatable { key, arguments, .. } => {
                assert_eq!(key, "k");
                assert_eq!(arguments.len(), 1);
            }
            other => panic!("expected a translatable, got {other:?}"),
        }
    }

    #[test]
    fn legacy_codes_become_styled_children() {
        let text = legacy("§7  §cRed");
        assert_eq!(text.children.len(), 2);
        assert_eq!(text.children[0].style.color.as_deref(), Some("gray"));
        assert_eq!(text.children[1].style.color.as_deref(), Some("red"));
    }
}
